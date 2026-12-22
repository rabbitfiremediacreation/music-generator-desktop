//! The one thread that owns the models: it loads them when a song needs them, keeps them
//! between songs and releases them after a while without work. With little memory it holds
//! only the models that are computing.

use super::session::{Session, Status, Wish, FRAME_RATE};
use crate::{
    condition::Texts,
    model::{decoder::SAMPLES_PER_FRAME, dit::Condition, lora::Source, precision::DitPrecision},
    plan::Plan,
    render::{Renderer, Sink, Take},
    stages::{Composer, Event, Listener, Outcome},
    timeline::Timeline,
};
use anyhow::{Context, Result};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicU8, Ordering},
        mpsc::{Receiver, RecvTimeoutError},
        Arc,
    },
    time::Duration,
};

/// Models without work for this long are released.
const IDLE: Duration = Duration::from_secs(10 * 60);

pub enum Job {
    /// Load the models ahead of the first song.
    Wake,
    Run(Arc<Session>),
}

/// Whether the models are in memory, as the app's start-up reads it.
#[derive(Default)]
pub struct Readiness(AtomicU8);

impl Readiness {
    const NAMES: [&'static str; 4] = ["cold", "loading", "ready", "failed"];

    fn set(&self, name: &str) {
        let index = Self::NAMES.iter().position(|known| *known == name);
        self.0.store(index.unwrap_or(0) as u8, Ordering::SeqCst);
    }

    pub fn name(&self) -> &'static str {
        Self::NAMES[usize::from(self.0.load(Ordering::SeqCst))]
    }
}

/// The models in memory: those that write a song and those that render it.
#[derive(Default)]
struct Models {
    composer: Option<Composer>,
    renderer: Option<Renderer>,
}

impl Models {
    /// Give the memory of every model back.
    fn release(&mut self) {
        *self = Self::default();
        let _ = mlx_rs::memory::clear_cache();
    }
}

pub struct Worker {
    /// Folder of the official model files.
    pub models: PathBuf,
    /// Precision of the language model and the text encoders: 4 or 8.
    pub bits: i32,
    /// Stays in the language model for as long as the service runs.
    pub lora: Option<Source>,
    pub dit_precision: DitPrecision,
    /// Release the models that write a song before those that render it are loaded, and all of
    /// them after the song. A song is written to its end first, so nothing else changes.
    pub low_vram: bool,
    pub readiness: Arc<Readiness>,
}

/// Passes what a computation produces on to its session and stops it when the user asks.
struct Follower<'a> {
    session: &'a Session,
    /// No audio tells how far a song is that is rendered in one pass, so its steps do.
    whole: bool,
    /// Frames of music written so far.
    music: usize,
}

impl Listener for Follower<'_> {
    fn cancelled(&self) -> bool {
        self.session.wish() != Wish::Run
    }

    fn event(&mut self, event: Event) -> Result<()> {
        match event {
            Event::Checkpoint(state) => {
                self.music = state.music.len();
                self.session.checkpoint(state)?;
            }
            Event::Planned(plan) => self.session.planned(serde_json::to_value(plan)?)?,
            Event::Score(text) => self.session.score(text),
            Event::Warning(warning) => eprintln!("flash-mlx: {warning}"),
            Event::Music { codes, limit } if self.whole => {
                self.music += codes.len();
                self.session.progress("music", self.music, limit);
            }
            Event::Step(_) | Event::Music { .. } => {}
        }
        Ok(())
    }
}

impl Sink for Follower<'_> {
    fn cancelled(&self) -> bool {
        self.session.wish() != Wish::Run
    }

    fn rendered(&mut self, done: usize, total: usize) {
        if self.whole {
            self.session.progress("dit", done, total);
        }
    }

    fn audio(&mut self, samples: &[f32], timeline: &Timeline) -> Result<()> {
        self.session.audio(samples, timeline)
    }
}

impl Worker {
    /// Work through the jobs until the service drops its end of the queue.
    pub fn run(self, jobs: Receiver<Job>) {
        let mut models = Models::default();
        loop {
            match jobs.recv_timeout(IDLE) {
                Ok(Job::Wake) => {
                    let _ = self.prepare(&mut models);
                }
                Ok(Job::Run(session)) => {
                    if let Err(error) = self.song(&mut models, &session) {
                        session.fail(&format!("{error:#}"));
                        eprintln!("flash-mlx: a song failed");
                    }
                    if self.low_vram {
                        self.release(&mut models);
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    if models.composer.is_some() {
                        self.release(&mut models);
                    }
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    fn release(&self, models: &mut Models) {
        models.release();
        self.readiness.set("cold");
    }

    /// Load what a song starts with.
    fn prepare(&self, models: &mut Models) -> Result<()> {
        if models.composer.is_none() {
            self.readiness.set("loading");
            let opened = self.open();
            self.readiness
                .set(if opened.is_ok() { "ready" } else { "failed" });
            *models = opened?;
        }
        Ok(())
    }

    fn open(&self) -> Result<Models> {
        let language = self.models.join(format!("lm-mlx-{}bit", self.bits));
        let drafter = self.models.join("drafter");
        let adapter = self.lora.as_ref().map(Source::load).transpose()?;
        let composer = Composer::open(&language, &drafter, self.bits, adapter)?;
        let renderer = (!self.low_vram).then(|| self.open_renderer()).transpose()?;
        Ok(Models {
            composer: Some(composer),
            renderer,
        })
    }

    fn open_renderer(&self) -> Result<Renderer> {
        Renderer::open(&self.models, self.dit_precision)
    }

    /// Compute a song from where it stands until it is complete or the user interrupts it.
    fn song(&self, models: &mut Models, session: &Session) -> Result<()> {
        if session.wish() != Wish::Run {
            return session.settle();
        }
        session.set_status(Status::Running)?;
        self.prepare(models)?;
        let composer = models
            .composer
            .as_ref()
            .context("The models are not loaded")?;
        let (record, mut timeline) = session.snapshot();
        let (song, mut state) = (&record.request.song, record.state.clone());
        if let Some(frames) = record.cut {
            state.rewind(frames, composer.text().music())?;
            if record.extends.is_some() {
                let seconds = frames as f64 / FRAME_RATE;
                composer.extend(song, &mut state, seconds)?;
            }
            session.checkpoint(&state)?;
        }
        // A new take keeps rendered audio, which only a window can go on from.
        let whole = !record.request.streaming && timeline.is_empty();
        let mut follower = Follower {
            session,
            whole,
            music: 0,
        };
        if composer.write(song, &mut state, &mut follower)? == Outcome::Paused {
            return session.settle();
        }
        record.ensure_extended(&state)?;
        let plan: Plan = serde_json::from_value(session.plan().context("The song has no plan")?)?;
        let texts = Texts::new(&plan, &song.caption, &song.lyrics);
        let text = composer.text();
        let (caption, lyrics) = (text.encode(&texts.caption)?, text.encode(&texts.lyrics)?);
        if self.low_vram {
            models.release();
        }
        let condition = Condition::encode(&self.models.join("dit"), caption, lyrics, self.bits)?;
        let renderer = match &mut models.renderer {
            Some(renderer) => renderer,
            missing => missing.insert(self.open_renderer()?),
        };
        let take = Take {
            music: &state.music,
            condition: &condition,
            sampler: &record.request.sampler(),
            redo: record.request.redo,
        };
        match whole {
            true => renderer.whole(&take, &mut timeline, &mut follower)?,
            false => renderer.windows(&take, &mut timeline, true, &mut follower)?,
        }
        mlx_rs::memory::clear_cache()?;
        match timeline.committed() == state.music.len() * SAMPLES_PER_FRAME {
            true => session.set_status(Status::Complete),
            false => session.settle(),
        }
    }
}
