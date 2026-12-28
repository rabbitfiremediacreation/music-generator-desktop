//! Run one accepted song: find or create its session, follow it and take over the result.
use super::{
    adapter::Adapter,
    api::{
        Action, Client, Create, Event, EventKind, Extension, Info, Stage, StageProgress, Status,
        SAMPLE_RATE,
    },
    jobs::{Job, Jobs},
    layout::Layout,
    music,
    precision::DitPrecision,
    release,
    retake::{is_resumable, requested, source},
    service::Launch,
    Flash, FlashOptions, NativeEngine, PROVIDER,
};
use crate::{
    catalog::Selection,
    db::Database,
    engine::{native::wav_metadata, progress::Progress},
    error::{message, Error, Result},
    lora::LoraUse,
    runtime::Operation,
    types::Settings,
};
use serde_json::{json, Value};
use std::{
    path::Path,
    time::{Duration, Instant},
};

/// Where a job names the session whose music it renders again instead of writing its own.
pub(crate) const RERENDERED: &str = "rerendered_session";
const POLL: Duration = Duration::from_millis(300);
/// For stopping and deleting together. Enough for a window; a whole song can take minutes until
/// the publisher's service listens.
const STOP_TIMEOUT: Duration = Duration::from_secs(10);

type Output = (Vec<u8>, String, Value);

/// Translate the stored job into the fields the service documents.
pub(super) fn create_request(params: &Value) -> Result<Create> {
    let options: FlashOptions = match &params["flash"] {
        Value::Null => FlashOptions::default(),
        value => serde_json::from_value(value.clone())?,
    };
    let duration = params["duration"].as_f64();
    let score = options.score().map(str::to_owned);
    let plan_caption = options.plan_caption();
    let lyrics = params["lyrics"].as_str().unwrap_or_default();
    Ok(Create {
        caption: crate::model_conditioning::saved(params)
            .or_else(|| params["caption"].as_str())
            .unwrap_or_default()
            .into(),
        // The service documents empty lyrics as the instrumental request.
        lyrics: if params["instrumental"] == true {
            String::new()
        } else {
            lyrics.into()
        },
        seed: params["seed"]
            .as_i64()
            .ok_or_else(|| message("Music generation requires a resolved seed"))?,
        steps: params["inference_steps"].as_u64().unwrap_or(16),
        cfg_scale: params["cfg_scale"].as_f64().unwrap_or(1.0),
        duration: duration.filter(|_| !options.auto_duration),
        max_duration: duration.filter(|_| options.auto_duration),
        abc: options.compose.filter(|_| score.is_none()),
        score_semitones: options.score_semitones.filter(|_| score.is_some()),
        score_octaves: options.score_octaves.filter(|_| score.is_some()),
        score,
        plan_caption_prompt: options.plan_caption_prompt && plan_caption.is_some(),
        plan_caption,
        sampling: options.sampling,
        sampler: options.sampler,
        redo: options.redo,
        streaming: options.streaming,
        bpm: options.bpm,
        keyscale: options.keyscale.filter(|value| !value.trim().is_empty()),
        timesignature: options
            .timesignature
            .filter(|value| !value.trim().is_empty()),
        language: options.language.filter(|value| !value.is_empty()),
    })
}

/// What the event stream has told so far. Repeated events change nothing.
#[derive(Default)]
struct Track {
    cursor: u64,
    frames: u64,
    plan: Value,
    score: Option<String>,
    error: Option<String>,
    stage: Option<StageProgress>,
}

impl Track {
    fn apply(&mut self, event: Event) {
        if event.seq <= self.cursor {
            return;
        }
        self.cursor = event.seq;
        match event.kind {
            EventKind::Metadata { metadata } => self.plan = metadata,
            EventKind::Abc { text } | EventKind::AbcFinal { text } => self.score = Some(text),
            EventKind::Audio { end } => self.frames = self.frames.max(end),
            EventKind::Error { message } => self.error = message,
            EventKind::Other => {}
        }
    }

    /// Report how far a song without audio is. A song in one pass has none until its end. The
    /// rendering starts when its music is written and stays without steps if nobody counts them.
    fn before_audio(&self) -> Progress {
        let Some(stage) = self.stage else {
            return Progress::new("planning");
        };
        let finished = stage.total.is_some_and(|total| stage.current >= total);
        let counted = |phase| Progress {
            step: Some(stage.current),
            total_steps: stage.total,
            ..Progress::new(phase)
        };
        match (stage.stage, finished) {
            (Stage::Music, false) => counted("lm"),
            (Stage::Music, true) => Progress::new("dit"),
            (Stage::Dit, false) => counted("dit"),
            (Stage::Dit, true) => Progress::new("vae"),
            (Stage::Other, _) => Progress::new("planning"),
        }
    }

    /// Report seconds of finished audio. The total stays open until the model has planned it.
    fn progress(&self, elapsed_seconds: u64) -> Progress {
        if self.frames == 0 {
            return Progress {
                elapsed_seconds,
                ..self.before_audio()
            };
        }
        let step = (self.frames / SAMPLE_RATE) as u32;
        let total = self.plan["duration"].as_f64().map(|n| n.ceil() as u32);
        Progress {
            step: Some(step),
            total_steps: total.filter(|total| *total >= step),
            elapsed_seconds,
            ..Progress::new("generation")
        }
    }

    /// Name the reason in words the interface can translate. MLX says `Unable to allocate` when
    /// memory is short; its other allocation errors have other causes and are shown as they are.
    fn failure(&self) -> Error {
        let reason = self.error.as_deref().unwrap_or_default();
        let lower = reason.to_ascii_lowercase();
        if ["out of memory", "insufficient memory", "unable to allocate"]
            .iter()
            .any(|sign| lower.contains(sign))
        {
            return message("flash_out_of_memory");
        }
        // The native engine's word for a new take in which the model ended the song at once.
        if lower.contains("wrote no new music") {
            return message("flash_no_new_music");
        }
        if reason.is_empty() {
            return message("flash_generation_failed");
        }
        message(format!("ACE Music v1 Flash: {reason}"))
    }
}

struct Run<'a> {
    flash: &'a Flash,
    db: &'a Database,
    operation: &'a Operation,
    jobs: Jobs,
    client: Client,
    launch: Launch,
    song: String,
    params: &'a Value,
    timeout: Duration,
    stop_timeout: Duration,
}

/// Generate on the app-owned service: the publisher's, or the app's own engine when `native`
/// names it. Consent and files were checked by the caller.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn generate(
    flash: &Flash,
    db: &Database,
    operation: &Operation,
    settings: &Settings,
    selection: &Selection,
    native: Option<NativeEngine<'_>>,
    params: &Value,
    progress: impl Fn(Progress),
) -> Result<Output> {
    super::consent::ensure(PROVIDER, &db.root)?;
    let layout = Layout::for_library(db)?;
    let (models, variant) = (Path::new(&settings.models_dir), &selection.synthesis);
    let launch = match native {
        Some(engine) => Launch::native(engine.program, engine.version, models, variant)?
            .with_engine_settings(DitPrecision::saved(params)?, engine.low_vram),
        None => Launch::new(&layout, models, variant)?,
    }
    .with_lora(Adapter::saved(&db.root, models, selection, params)?);
    progress(Progress::new("loading"));
    let client = flash
        .service
        .start(&layout, &launch, &operation.cancellation())
        .await?;
    let run = Run {
        flash,
        db,
        operation,
        jobs: Jobs::new(&layout),
        client,
        launch,
        song: operation
            .song_id()
            .ok_or_else(|| message("Music generation requires a queued song"))?,
        params,
        timeout: Duration::from_secs_f64(settings.timeout_minutes * 60.0),
        stop_timeout: STOP_TIMEOUT,
    };
    let result = run.execute(progress).await;
    // A finished song stays available to a running preview until the next one starts.
    if result.is_err() {
        flash.live.clear();
    }
    result
}

/// Forget the link once the song is stored in the library.
pub(crate) fn finished(data: &Path, song: &str) {
    Jobs::new(&Layout::new(data)).remove(song);
}

impl Run<'_> {
    async fn execute(&self, progress: impl Fn(Progress)) -> Result<Output> {
        let session = self.session().await?;
        self.flash.live.begin(&self.song, &session, &self.client);
        let mut track = Track::default();
        let followed = self.follow(&session, &mut track, progress).await;
        match followed {
            Ok(draft) => self.export(&session, &track, draft).await,
            // A closing app keeps the session; the restored queue continues it.
            Err(Error::Cancelled) if self.operation.is_shutting_down() => Err(Error::Cancelled),
            Err(error) => {
                self.discard(&session).await;
                Err(error)
            }
        }
    }

    /// Reuse the session recorded for this song, or create exactly one.
    async fn session(&self) -> Result<String> {
        if let Some(job) = self.jobs.get(&self.song) {
            let known = match &job.session {
                Some(id) => Some(id.clone()),
                None => self.find_unconfirmed(&job.earlier).await?,
            };
            if let Some(id) = known {
                if let Some(id) = self.continue_session(&id).await? {
                    return Ok(id);
                }
            }
        }
        let earlier = self.sessions_with_seed().await?;
        self.jobs.put(
            &self.song,
            &Job {
                session: None,
                earlier: earlier.clone(),
            },
        )?;
        let id = match self.request().await {
            Ok(id) => id,
            Err(error) => self.recover_request(error, &earlier).await?,
        };
        self.jobs.confirm(&self.song, &id)?;
        Ok(id)
    }

    async fn continue_session(&self, id: &str) -> Result<Option<String>> {
        let Some(session) = self.client.session(id).await? else {
            return Ok(None);
        };
        if !is_resumable(session.status) {
            let _ = self.client.delete(id).await;
            return Ok(None);
        }
        self.jobs.confirm(&self.song, id)?;
        if matches!(session.status, Status::Paused | Status::Pausing) {
            self.client.control(id, Action::Resume).await?;
        }
        Ok(Some(session.id))
    }

    async fn request(&self) -> Result<String> {
        if let Some(source) = self.params[RERENDERED].as_str() {
            let steps = create_request(self.params)?.steps;
            return Ok(self.client.rerender(source, steps).await?.id);
        }
        let session = match requested(self.params) {
            Some(retake) => {
                let duration = self.params["duration"].as_f64().unwrap_or_default();
                let lora: Option<LoraUse> = serde_json::from_value(self.params["lora"].clone())?;
                let engine = self.launch.engine;
                let source = source(self.db, engine, &retake, duration, lora.as_ref())?;
                let seed = self.params["seed"].as_i64().unwrap_or_default();
                let extension = match retake.extend {
                    true => Some(Extension {
                        duration,
                        lyrics: create_request(self.params)?.lyrics,
                    }),
                    false => None,
                };
                self.client
                    .retake(&source, retake.seconds, seed, extension.as_ref())
                    .await?
            }
            None => self.client.create(&create_request(self.params)?).await?,
        };
        Ok(session.id)
    }

    /// A lost answer does not mean a lost request, so look for it and never send it twice.
    async fn recover_request(&self, error: Error, earlier: &[String]) -> Result<String> {
        if !matches!(error, Error::Http(_)) {
            self.jobs.remove(&self.song);
            return Err(error);
        }
        self.find_unconfirmed(earlier)
            .await?
            .ok_or_else(|| message("flash_request_unconfirmed"))
    }

    async fn find_unconfirmed(&self, earlier: &[String]) -> Result<Option<String>> {
        let sessions = self.sessions_with_seed().await?;
        Ok(sessions.into_iter().find(|id| !earlier.contains(id)))
    }

    async fn sessions_with_seed(&self) -> Result<Vec<String>> {
        let seed = self.params["seed"].as_i64();
        let sessions = self.client.recent().await?;
        Ok(sessions
            .into_iter()
            .filter(|session| session.seed == seed)
            .map(|session| session.id)
            .collect())
    }

    /// Poll until the session ends. Returns whether the user asked to keep a partial result.
    async fn follow(
        &self,
        session: &str,
        track: &mut Track,
        progress: impl Fn(Progress),
    ) -> Result<bool> {
        let cancel = self.operation.cancellation();
        let mut active = Duration::ZERO;
        let mut last = Instant::now();
        loop {
            let page = tokio::select! {
                biased;
                _ = cancel.cancelled() => return Err(Error::Cancelled),
                page = self.client.events(session, track.cursor) => page,
            };
            let page = match page {
                Ok(page) => page,
                Err(_) if !self.flash.service.is_alive() => {
                    return Err(message("flash_service_stopped"))
                }
                Err(error) => return Err(error),
            };
            let (status, full) = (page.status, page.is_full());
            track.stage = page.progress;
            page.events.into_iter().for_each(|event| track.apply(event));
            self.flash
                .live
                .update(status, track.frames, track.score.as_deref());
            if full {
                continue;
            }
            match status {
                Status::Complete => return Ok(false),
                Status::Stopped if self.flash.live.keeps_draft() => return Ok(true),
                Status::Stopped => return Err(message("flash_generation_failed")),
                Status::Failed => return Err(track.failure()),
                _ => {}
            }
            // Time the user spends in a pause does not count towards the limit.
            if status != Status::Paused {
                active += last.elapsed();
            }
            last = Instant::now();
            if active > self.timeout {
                return Err(Error::EngineTimeout {
                    operation: "ACE Music v1 Flash".into(),
                    minutes: self.timeout.as_secs() / 60,
                });
            }
            progress(track.progress(active.as_secs()));
            tokio::select! {
                _ = cancel.cancelled() => return Err(Error::Cancelled),
                _ = tokio::time::sleep(POLL) => {}
            }
        }
    }

    /// Take over the finished file after checking that it decodes and has the confirmed length.
    async fn export(&self, session: &str, track: &Track, draft: bool) -> Result<Output> {
        let cancel = self.operation.cancellation();
        let wav = tokio::select! {
            _ = cancel.cancelled() => return Err(Error::Cancelled),
            wav = self.client.wav(session) => wav?,
        };
        let seconds = crate::audio_facts::duration(&wav)?;
        let expected = track.frames as f64 / SAMPLE_RATE as f64;
        if expected == 0.0 || (seconds - expected).abs() > 0.5 {
            return Err(message("flash_audio_invalid"));
        }
        let info = self.client.info().await.unwrap_or_default();
        let meta = wav_metadata(
            &wav,
            self.params,
            self.metadata(session, track, draft, &info)?,
        )?;
        Ok((wav, "wav".into(), meta))
    }

    fn metadata(&self, session: &str, track: &Track, draft: bool, info: &Info) -> Result<Value> {
        let layout = Layout::for_library(self.db)?;
        let music = music::fingerprint(self.launch.engine, &layout, session);
        let retake = requested(self.params);
        // What follows on a kept beginning is always rendered piece by piece.
        let streaming = retake.is_some() || self.params["flash"]["streaming"] != false;
        Ok(json!({
            "seed": self.params["seed"],
            "backend": info.lm_backend,
            "runtime": self.launch.engine.name(),
            "runtime_version": self.launch.version,
            "flash": {
                "session_id": session,
                "model_revision": release::MODEL_REVISION,
                "precision": info.flash_precision,
                "dit_precision": info.dit_precision,
                "low_vram": info.low_vram,
                "audio_backend": info.audio_backend,
                "audio_device": info.audio_device,
                "plan": track.plan,
                "score": track.score,
                "music": music,
                "draft": draft,
                "retake": retake,
                "streaming": streaming,
            },
        }))
    }

    /// Stop and delete a session nobody will use. A service that does not manage that within
    /// `stop_timeout` is ended, so that the next song neither waits for it nor uses it. What it
    /// leaves behind is up to the cleanup in settings.
    async fn discard(&self, session: &str) {
        let removed = tokio::time::timeout(self.stop_timeout, self.remove(session)).await;
        if removed.is_err() {
            self.flash.service.abort();
        }
        self.jobs.remove(&self.song);
    }

    async fn remove(&self, session: &str) {
        let _ = self.client.control(session, Action::Stop).await;
        while self.may_compute(session).await {
            tokio::time::sleep(POLL).await;
        }
        let _ = self.client.delete(session).await;
    }

    /// Only a confirmed end counts. A failed request says nothing while the service is alive.
    async fn may_compute(&self, session: &str) -> bool {
        match self.client.session(session).await {
            Ok(Some(current)) => !matches!(
                current.status,
                Status::Stopped | Status::Failed | Status::Complete | Status::Paused
            ),
            Ok(None) => false,
            Err(_) => self.flash.service.is_alive(),
        }
    }
}

#[cfg(test)]
pub(super) mod tests;
