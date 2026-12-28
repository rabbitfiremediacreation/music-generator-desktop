mod inference;
mod queue;
mod separation;
mod torch;
pub(crate) mod tracks;
use super::{copy, engine, export, managed_dir, model, native, source};
use crate::{
    error::{message, Error, Result},
    media_folder::MediaFolder,
    runtime::Operation,
    state::AppState,
    types::{id, now, StemEngine},
};
pub(crate) use queue::Work;
use rusqlite::{params, OptionalExtension, Row};
pub use separation::{from_song, FromSong, Input, Options};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

const JOB_FIELDS: &str =
    "j.id,j.request,j.status,j.phase,j.error,j.created_at,j.finished_at,j.result,s.data";

#[derive(Clone, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Quality {
    Fast,
    Standard,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Request {
    pub source_id: String,
    pub pin: model::Pin,
    pub name: String,
    #[serde(default)]
    pub folder_id: Option<String>,
    pub start: f64,
    pub end: Option<f64>,
    pub quality: Quality,
    pub overlap: f64,
    #[serde(flatten)]
    pub inference: inference::Inference,
    pub outputs: Vec<String>,
    #[serde(default)]
    pub preview: bool,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Project {
    pub rate: u32,
    pub channels: u32,
    pub frames: u64,
    pub source_start_frame: u64,
    pub source_frames: u64,
    pub roles: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub muted_roles: Vec<String>,
    pub engine: String,
    pub engine_version: String,
    pub architecture: String,
    pub backend: String,
    pub weights_sha256: String,
    pub expected_roles: Vec<String>,
    pub original_peak: f32,
    pub track_peaks: Vec<f32>,
}

#[derive(Clone, Serialize)]
pub struct Job {
    pub id: String,
    pub request: Request,
    pub status: String,
    pub phase: String,
    pub error: Option<String>,
    pub created_at: String,
    pub finished_at: Option<String>,
    pub project: Option<Project>,
    pub source: source::Source,
}

impl Job {
    fn preflight(&self, state: &AppState) -> Result<Preflight> {
        check_source(state, &self.request, &self.source, Origin::Saved)
    }

    pub fn complete(&self) -> Result<&Project> {
        self.project
            .as_ref()
            .filter(|_| self.status == "done")
            .ok_or_else(|| message("stem_project_not_ready"))
    }

    pub fn audio_path(&self, media: &MediaFolder, role: &str) -> Result<PathBuf> {
        if role != "original" && !self.complete()?.roles.iter().any(|item| item == role) {
            return Err(message("stem_asset_missing"));
        }
        self.complete()?;
        let dir = managed_dir(media, "projects", &self.id)?;
        super::file(&dir, &format!("{role}.wav"))
    }
}

fn row(row: &Row<'_>) -> rusqlite::Result<Job> {
    Ok(Job {
        id: row.get(0)?,
        request: crate::db::parse_json(row.get(1)?)?,
        status: row.get(2)?,
        phase: row.get(3)?,
        error: row.get(4)?,
        created_at: row.get(5)?,
        finished_at: row.get(6)?,
        project: row
            .get::<_, Option<String>>(7)?
            .map(crate::db::parse_json)
            .transpose()?,
        source: crate::db::parse_json(row.get(8)?)?,
    })
}

pub fn list(
    state: &AppState,
    song_id: Option<&str>,
    source_id: Option<&str>,
    folder_id: Option<&str>,
    offset: u32,
) -> Result<Vec<Job>> {
    let con = state.db.lock();
    let mut query = con.prepare(&format!(
        "SELECT {JOB_FIELDS} FROM stem_jobs j JOIN stem_sources s ON s.id=j.source_id
         WHERE (?1 IS NULL OR s.song_id=?1) AND (?2 IS NULL OR j.source_id=?2)
         AND (?3 IS NULL OR (?3='none' AND (json_extract(j.request,'$.folder_id') IS NULL OR
              NOT EXISTS(SELECT 1 FROM folders WHERE id=json_extract(j.request,'$.folder_id'))))
              OR json_extract(j.request,'$.folder_id')=?3)
         ORDER BY j.created_at DESC,j.rowid DESC LIMIT 40 OFFSET ?4"
    ))?;
    let rows = query.query_map(params![song_id, source_id, folder_id, offset], row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

pub fn get(state: &AppState, id: &str) -> Result<Job> {
    state.db.lock().query_row(
        &format!("SELECT {JOB_FIELDS} FROM stem_jobs j JOIN stem_sources s ON s.id=j.source_id WHERE j.id=?1"),
        [id], row,
    ).optional()?.ok_or_else(|| message("stem_project_missing"))
}

pub fn latest_for_song(state: &AppState, song_id: &str) -> Result<Job> {
    state
        .db
        .lock()
        .query_row(
            &format!(
                "SELECT {JOB_FIELDS} FROM stem_jobs j JOIN stem_sources s ON s.id=j.source_id
                  WHERE s.song_id=?1 AND j.status='done' AND json_extract(j.request,'$.preview')=0
                  ORDER BY j.created_at DESC,j.rowid DESC LIMIT 1"
            ),
            [song_id],
            row,
        )
        .optional()?
        .ok_or_else(|| message("stem_project_missing"))
}

pub fn enqueue(state: &AppState, mut request: Request) -> Result<String> {
    state.runtime.enqueue(|| {
        request.inference.engine = Some(preflight(state, &request)?.engine);
        if let Some(folder) = &request.folder_id {
            let exists: bool = state.db.lock().query_row("SELECT EXISTS(SELECT 1 FROM folders WHERE id=?1)", [folder], |row| row.get(0))?;
            if !exists { return Err(message("stem_folder_missing")); }
        }
        let id = id();
        state.db.lock().execute(
            "INSERT INTO stem_jobs(id,source_id,request,status,phase,created_at) VALUES(?1,?2,?3,'queued','queued',?4)",
            params![id, request.source_id, serde_json::to_string(&request)?, now()],
        )?;
        Ok(id)
    })
}

#[derive(Serialize)]
pub struct Preflight {
    #[serde(skip)]
    engine: StemEngine,
    pub frames: u64,
    pub first: u64,
    pub source_frames: u64,
    pub bytes: u64,
    pub seconds: f64,
}

enum Origin {
    New,
    Saved,
}

fn select_engine(
    request: &Request,
    preference: StemEngine,
    native: bool,
    torch: bool,
    origin: Origin,
) -> Result<StemEngine> {
    let standard = request.inference.backend.is_none()
        && request.inference.default_chunking()
        && matches!(request.quality, Quality::Standard)
        && request.overlap == 0.25;
    let selected = match request.inference.engine {
        // Older versions saved the preference even when the job required PyTorch.
        // Also keep queued jobs runnable if audio.cpp was removed before they started.
        Some(StemEngine::AudioCpp)
            if matches!(origin, Origin::Saved) && torch && (!native || !standard) =>
        {
            StemEngine::Pytorch
        }
        Some(engine) => engine,
        None if !native => StemEngine::Pytorch,
        None if !torch => StemEngine::AudioCpp,
        None if !standard => StemEngine::Pytorch,
        None => preference,
    };
    match selected {
        StemEngine::AudioCpp if !native => Err(message("stem_backend_unavailable")),
        StemEngine::AudioCpp if !standard && torch => Err(message("stem_native_engine_hint")),
        StemEngine::AudioCpp if !standard => Err(message("stem_native_standard_only")),
        StemEngine::Pytorch if !torch && native => Err(message("stem_native_standard_only")),
        StemEngine::Pytorch if !torch => Err(message("stem_engine_missing")),
        _ => Ok(selected),
    }
}

pub fn preflight(state: &AppState, request: &Request) -> Result<Preflight> {
    let source = source::get(state, &request.source_id)?;
    check_source(state, request, &source, Origin::New)
}

fn check_source(
    state: &AppState,
    request: &Request,
    source: &source::Source,
    origin: Origin,
) -> Result<Preflight> {
    source.audio_path(&state.db.media()?)?;
    let decoded_bytes = if source.decoded || source.extension == "wav" {
        0
    } else {
        source.audio.frames * u64::from(source.audio.channels) * 4 + 56
    };
    check(
        state,
        request,
        source.audio.rate,
        source.audio.frames,
        decoded_bytes,
        origin,
    )
}

/// Everything that has to fit before a recording of this rate and length can be separated.
fn check(
    state: &AppState,
    request: &Request,
    source_rate: u32,
    length: u64,
    decoded_bytes: u64,
    origin: Origin,
) -> Result<Preflight> {
    let artifact = model::ready_file(state, &request.pin)?;
    let profile = model::get(&request.pin.model)?;
    if request.name.trim().is_empty()
        || request.name.chars().count() > 160
        || !request.overlap.is_finite()
        || !(0.0..=0.99).contains(&request.overlap)
        || request.outputs.is_empty()
        || request
            .outputs
            .iter()
            .any(|role| !inference::supported_output(role, profile.roles, profile.vocals_role()))
        || request
            .outputs
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len()
            != request.outputs.len()
    {
        return Err(message("stem_parameters"));
    }
    let rate = f64::from(source_rate);
    let seconds = length as f64 / rate;
    let end = request.end.unwrap_or(seconds);
    if !request.start.is_finite()
        || !end.is_finite()
        || request.start < 0.0
        || end <= request.start
        || end > seconds
        || (request.preview && end - request.start > 20.0)
    {
        return Err(message("stem_range"));
    }
    let first = (request.start * rate).round() as u64;
    let end = (end * rate).round() as u64;
    let source_frames = end
        .checked_sub(first)
        .filter(|count| *count > 0)
        .ok_or_else(|| message("stem_range"))?;
    let frames = super::resample::project_frames(source_frames, source_rate);
    if !request.inference.valid()
        || (profile.is_mega53()
            && (!request.inference.default_chunking()
                || request.overlap != 0.5
                || !matches!(request.quality, Quality::Standard)))
    {
        return Err(message("stem_parameters"));
    }
    if !request.inference.fits_window(frames) {
        return Err(message("stem_window_range"));
    }
    if frames > u64::from((u32::MAX - 1024) / 8) {
        return Err(message("stem_range"));
    }
    let bytes = (frames * 8 + 1024) * (request.outputs.len() as u64 + 1);
    let media = state.db.media()?;
    let parent = media.stems().join("projects");
    media.create(&parent)?;
    let engine = select_engine(
        request,
        native::preference(state.db.settings()?.stem_engine),
        profile.native_available(state),
        engine::installed(state),
        origin,
    )?;
    let native_bytes = if engine == StemEngine::AudioCpp {
        // The decoded scratch WAV is gone before audio.cpp creates its output files.
        let track = frames * 8 + 1024;
        track + decoded_bytes.max(track * profile.roles.len() as u64)
    } else {
        0
    };
    crate::download::ensure_space(
        &parent,
        bytes + native_bytes + artifact.bytes + 8 * 1024 * 1024,
    )?;
    drop(tempfile::NamedTempFile::new_in(&parent)?);
    Ok(Preflight {
        engine,
        frames,
        first,
        source_frames,
        bytes,
        seconds: frames as f64 / f64::from(model::RATE),
    })
}

pub fn cancel(state: &AppState, id: &str) -> Result<bool> {
    state.runtime.cancel_song(id, || {
        Ok(state.db.lock().execute(
            "UPDATE stem_jobs SET status='cancelled',phase='cancelled',finished_at=?2
             WHERE id=?1 AND status IN ('queued','running')",
            params![id, now()],
        )? == 1)
    })
}

pub fn retry(state: &AppState, id: &str) -> Result<()> {
    state.runtime.enqueue(|| {
        get(state, id)?.preflight(state)?;
        if state.db.lock().execute(
            "UPDATE stem_jobs SET status='queued',phase='queued',error=NULL,finished_at=NULL
             WHERE id=?1 AND status IN ('error','cancelled')",
            [id],
        )? != 1
        {
            return Err(message("stem_retry_unavailable"));
        }
        Ok(())
    })
}

pub async fn run(state: &AppState, id: &str, operation: &Operation, notify: impl Fn()) {
    let result = separate(state, id, operation, &notify).await;
    if let Err(error) = result {
        let (status, phase, text) = match error {
            Error::Cancelled if state.runtime.is_shutdown() => {
                ("error", "interrupted", Some("stem_interrupted".into()))
            }
            Error::Cancelled => ("cancelled", "cancelled", None),
            _ => ("error", "error", Some(error.to_string())),
        };
        let _ = state.db.lock().execute(
            "UPDATE stem_jobs SET status=?2,phase=?3,error=?4,finished_at=?5 WHERE id=?1 AND status='running'",
            params![id, status, phase, text, now()],
        );
    }
    notify();
}

async fn separate(
    state: &AppState,
    id: &str,
    operation: &Operation,
    notify: &impl Fn(),
) -> Result<()> {
    let cancel = operation.cancellation();
    let job = get(state, id)?;
    if job.status != "running" || cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    let request = &job.request;
    let range = job.preflight(state)?;
    let media = state.db.media()?;
    let source = job.source.audio_path(&media)?;
    let original = job.source.original(&media)?;
    if crate::verification::hash_file_with_progress(&original, &cancel, |_, _| {}).await?
        != job.source.hash
    {
        return Err(message("stem_source_changed"));
    }
    let target = managed_dir(&media, "projects", id)?;
    let staging = tempfile::Builder::new()
        .prefix(".project-")
        .tempdir_in(target.parent().expect("projects"))?;
    let phase = |phase: &str| {
        let _ = state.db.lock().execute(
            "UPDATE stem_jobs SET phase=?2 WHERE id=?1 AND status='running'",
            params![id, phase],
        );
        notify();
    };
    let input = Recording {
        path: &source,
        rate: job.source.audio.rate,
        range: &range,
    };
    let project = render(state, request, input, staging.path(), &cancel, &phase).await?;
    phase("saving");
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    std::fs::rename(staging.path(), &target)?;
    let update = state.db.lock().execute(
        "UPDATE stem_jobs SET status='done',phase='done',result=?2,finished_at=?3 WHERE id=?1 AND status='running'",
        params![id, serde_json::to_string(&project)?, now()],
    );
    if !matches!(update, Ok(1)) {
        let _ = std::fs::remove_dir_all(target);
    }
    update?;
    Ok(())
}

/// The decoded audio a separation works on.
#[derive(Clone, Copy)]
pub(super) struct Recording<'a> {
    pub(super) path: &'a Path,
    pub(super) rate: u32,
    pub(super) range: &'a Preflight,
}

/// Separate a recording into the empty `folder`, which then holds one float WAV file per output
/// and the original at the rate of the model.
async fn render(
    state: &AppState,
    request: &Request,
    input: Recording<'_>,
    folder: &Path,
    cancel: &CancellationToken,
    phase: &impl Fn(&str),
) -> Result<Project> {
    let range = input.range;
    let (weight, artifact) = model::verify(state, &request.pin, cancel).await?;
    let profile = model::get(&request.pin.model)?;
    let muted_roles = if profile.is_mega53() {
        model::mega53::muted_roles(&request.outputs)
    } else {
        Vec::new()
    };
    // The subprocess reads its weights next to the project, even when the configured
    // model folder is protected by a macOS security-scoped bookmark.
    let local_weight = folder.join(&artifact.file);
    let try_native = range.engine == StemEngine::AudioCpp;
    if profile.is_mega53() || try_native {
        engine::copy_verified_asset(&weight, &local_weight, &artifact.sha256, cancel).await?;
    } else {
        copy::file(&weight, &local_weight, cancel).await?;
    }
    let local_config = if profile.is_mega53() {
        let file = profile.configuration(&request.pin)?;
        let models = state.db.settings()?.models_dir;
        let target = folder.join(&file.file);
        engine::copy_verified_asset(
            &file.path(Path::new(&models)),
            &target,
            &file.sha256,
            cancel,
        )
        .await?;
        Some(target)
    } else {
        None
    };
    let timeout = Duration::from_secs_f64(
        state.db.settings()?.timeout_minutes.clamp(1.0, 24.0 * 60.0) * 60.0,
    );
    let started = tokio::time::Instant::now();
    state.stop_engine();
    let native_used = if try_native {
        let native = native::Separation {
            profile,
            weights: &local_weight,
            artifact: &artifact,
            staging: folder,
        };
        match native
            .run(state, input, &request.outputs, cancel, timeout, phase)
            .await
        {
            Ok(()) => true,
            Err(Error::Cancelled) => return Err(Error::Cancelled),
            Err(error) if !engine::installed(state) => return Err(error),
            Err(error) => {
                engine::note_native_fallback(state, &error);
                false
            }
        }
    } else {
        false
    };
    let backend = if native_used {
        native::BACKEND
    } else {
        let config = folder.join("request.json");
        std::fs::write(
            &config,
            serde_json::to_vec(&serde_json::json!({
                "weights":local_weight, "configuration":local_config, "engine":profile.engine,
                "muted_roles":muted_roles, "input":input.path, "output":folder, "first":range.first,
                "frames":range.source_frames, "source_rate":input.rate,
                "inference":request.inference, "roles":profile.roles, "outputs":request.outputs, "quality":request.quality, "overlap":request.overlap,
            }))?,
        )?;
        let backend = torch::separate(
            state,
            &config,
            cancel,
            timeout.saturating_sub(started.elapsed()),
            phase,
        )
        .await?;
        std::fs::remove_file(config)?;
        backend
    };
    let (original_peak, track_peaks) = {
        let roles = request.outputs.clone();
        let folder = folder.to_owned();
        let frames = range.frames;
        let cancel = cancel.clone();
        tokio::task::spawn_blocking(move || {
            let original = super::mix::verify_wave(&folder.join("original.wav"), frames, &cancel)?;
            let peaks = roles
                .iter()
                .map(|role| {
                    super::mix::verify_wave(&folder.join(format!("{role}.wav")), frames, &cancel)
                })
                .collect::<Result<Vec<_>>>()?;
            Ok::<_, Error>((original, peaks))
        })
        .await
        .map_err(|_| message("stem_output_invalid"))??
    };
    std::fs::remove_file(local_weight)?;
    if let Some(path) = local_config {
        std::fs::remove_file(path)?;
    }
    if try_native || request.inference.engine == Some(StemEngine::AudioCpp) {
        engine::note_native_result(state, native_used, backend);
    }
    Ok(Project {
        rate: model::RATE,
        channels: 2,
        frames: range.frames,
        source_start_frame: range.first,
        source_frames: range.source_frames,
        roles: request.outputs.clone(),
        muted_roles,
        engine: if native_used {
            "audio.cpp"
        } else {
            profile.engine
        }
        .into(),
        engine_version: if native_used {
            native::version()
        } else {
            profile.engine_version.into()
        },
        architecture: profile.architecture.into(),
        backend: backend.into(),
        weights_sha256: artifact.sha256,
        expected_roles: request.outputs.clone(),
        original_peak,
        track_peaks,
    })
}

pub async fn run_export(state: &AppState, id: &str, operation: &Operation, notify: impl Fn()) {
    export::run(state, id, &operation.cancellation(), notify).await;
}
