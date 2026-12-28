//! One song of the service: its request, how far it got and what it produced, kept in a
//! folder so that it continues after a pause or a restart.

use crate::{
    audio,
    model::{decoder::SAMPLES_PER_FRAME, lora::Identity, precision::DitPrecision},
    plan::MAX_SECONDS,
    stages::{State, Step},
    timeline::{from_bytes, Timeline},
    Request,
};
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    fs::{File, OpenOptions},
    io::{Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU8, Ordering},
        Mutex, MutexGuard,
    },
};

const RECORD: &str = "session.json";
const AUDIO: &str = "audio.f32";
const WAV: &str = "song.wav";
/// Interleaved stereo, 32-bit float.
const BYTES_PER_SAMPLE: usize = 8;
const SAMPLE_RATE: usize = 48_000;
pub const FRAME_RATE: f64 = 25.0;
/// The app reads a full page as "more may be waiting".
const EVENT_PAGE: usize = 256;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Queued,
    Running,
    Pausing,
    Paused,
    Stopped,
    Complete,
    Failed,
}

impl Status {
    pub fn is_active(self) -> bool {
        matches!(self, Self::Queued | Self::Running | Self::Pausing)
    }
}

/// What the user wants a song to do next.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Wish {
    Run,
    Pause,
    Stop,
}

/// What a new take that goes past the song's old end asks for.
#[derive(Clone, Debug, Deserialize)]
pub struct Extension {
    /// Length of the whole song in seconds.
    pub duration: f64,
    /// Text of the whole song, if more is to be sung.
    pub lyrics: Option<String>,
}

/// What decides, next to the request, how a song sounds. It stays the same for the whole song.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Setup {
    /// The adapter the song is written with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lora: Option<Identity>,
    #[serde(default, skip_serializing_if = "DitPrecision::is_default")]
    pub dit_precision: DitPrecision,
}

/// The part of a session that is saved as JSON.
#[derive(Clone, Deserialize, Serialize)]
pub struct Record {
    pub id: String,
    pub status: Status,
    /// Seconds since 1970, for the order of the list.
    pub created: u64,
    pub request: Request,
    #[serde(flatten)]
    pub setup: Setup,
    pub state: State,
    /// A new take that still has to go back to this many frames of music.
    pub cut: Option<usize>,
    /// Frames of the song this take has to go past.
    #[serde(default)]
    pub extends: Option<usize>,
    pub plan: Option<Value>,
    pub error: Option<String>,
}

impl Record {
    /// Give a new take of a song of `old` frames the length and text of `extension`. It keeps the
    /// descriptions of the song, so only here it is known whether the new text fits beside them.
    fn extend(&mut self, old: usize, extension: Extension) -> Result<()> {
        let frames = extension.duration * FRAME_RATE;
        ensure!(
            frames >= (old + 1) as f64 && extension.duration <= MAX_SECONDS,
            "The new length has to be past the end of the song and at most {MAX_SECONDS} s"
        );
        let song = &mut self.request.song;
        song.given.duration = Some(extension.duration);
        if let Some(lyrics) = extension.lyrics {
            song.lyrics = lyrics.trim().to_owned();
        }
        song.ensure_later_prompt_fits()?;
        if let Some(plan) = &mut self.plan {
            plan["duration"] = json!(extension.duration);
        }
        self.extends = Some(old);
        Ok(())
    }

    /// The model may end the music early; a song that did not get longer is no extension.
    pub fn ensure_extended(&self, state: &State) -> Result<()> {
        ensure!(
            self.extends.is_none_or(|old| state.music.len() > old),
            "The model wrote no new music past the old end"
        );
        Ok(())
    }
}

struct Inner {
    record: Record,
    timeline: Timeline,
    events: Vec<(u64, Value)>,
    sequence: u64,
    /// How far the current stage is, as the official service reports it beside the events.
    progress: Option<Value>,
}

pub struct Session {
    pub id: String,
    directory: PathBuf,
    wish: AtomicU8,
    inner: Mutex<Inner>,
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let temporary = path.with_extension("tmp");
    std::fs::write(&temporary, serde_json::to_vec(value)?)?;
    Ok(std::fs::rename(temporary, path)?)
}

impl Session {
    /// A new song in its own folder. `audio` is what a new take keeps of its source.
    pub fn create(
        directory: PathBuf,
        record: Record,
        timeline: Timeline,
        audio: &[u8],
    ) -> Result<Self> {
        std::fs::create_dir_all(&directory)?;
        timeline.save(&directory)?;
        std::fs::write(directory.join(AUDIO), audio)?;
        let session = Self::new(directory, record, timeline);
        session.save()?;
        Ok(session)
    }

    /// A song saved earlier. One that was being computed when the service ended is paused.
    pub fn load(directory: PathBuf) -> Result<Self> {
        let bytes = std::fs::read(directory.join(RECORD))?;
        let mut record: Record = serde_json::from_slice(&bytes)?;
        let timeline = Timeline::load(&directory)?;
        let audio = OpenOptions::new().write(true).open(directory.join(AUDIO))?;
        let committed = (timeline.committed() * BYTES_PER_SAMPLE) as u64;
        ensure!(
            audio.metadata()?.len() >= committed,
            "The saved audio is too short"
        );
        audio.set_len(committed)?;
        if record.status.is_active() {
            record.status = Status::Paused;
        }
        let session = Self::new(directory, record, timeline);
        session.save()?;
        Ok(session)
    }

    fn new(directory: PathBuf, record: Record, timeline: Timeline) -> Self {
        let session = Self {
            id: record.id.clone(),
            directory,
            wish: AtomicU8::new(Wish::Run as u8),
            inner: Mutex::new(Inner {
                record,
                timeline,
                events: Vec::new(),
                sequence: 0,
                progress: None,
            }),
        };
        session.recall();
        session
    }

    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn save(&self) -> Result<()> {
        write_json(&self.directory.join(RECORD), &self.inner().record)
    }

    /// Tell a new listener what the song already has: plan, score and finished audio. An
    /// extension still has the score of its source until it is cut, which is not its own.
    fn recall(&self) {
        let (plan, score, committed) = {
            let inner = self.inner();
            let record = &inner.record;
            let foreign = record.cut.is_some() && record.extends.is_some();
            let score = record.state.score.clone().filter(|_| !foreign);
            (record.plan.clone(), score, inner.timeline.committed())
        };
        if let Some(plan) = plan {
            self.emit(json!({"event": "metadata", "metadata": plan}));
        }
        if let Some(score) = score {
            self.emit(json!({"event": "abc_final", "text": score}));
        }
        if committed > 0 {
            self.emit(json!({"event": "audio", "start": 0, "end": committed}));
        }
    }

    /// Add an event. Only the newest score is kept: each one holds the whole text so far.
    fn emit(&self, event: Value) {
        let mut inner = self.inner();
        if event["event"] == "abc" {
            inner
                .events
                .retain(|(_, earlier)| earlier["event"] != "abc");
        }
        inner.sequence += 1;
        let mut event = event;
        event["seq"] = json!(inner.sequence);
        let sequence = inner.sequence;
        inner.events.push((sequence, event));
    }

    pub fn status(&self) -> Status {
        self.inner().record.status
    }

    pub fn seed(&self) -> u64 {
        self.inner().record.request.song.seed
    }

    pub fn setup(&self) -> Setup {
        self.inner().record.setup.clone()
    }

    pub fn created(&self) -> u64 {
        self.inner().record.created
    }

    pub fn wish(&self) -> Wish {
        match self.wish.load(Ordering::SeqCst) {
            0 => Wish::Run,
            1 => Wish::Pause,
            _ => Wish::Stop,
        }
    }

    pub fn set_status(&self, status: Status) -> Result<()> {
        {
            let mut inner = self.inner();
            inner.record.status = status;
            inner.progress = None;
        }
        self.save()
    }

    /// Ask for a pause, a stop or to go on. A song that is not being computed changes at once.
    pub fn ask(&self, wish: Wish) -> Result<Status> {
        let status = self.status();
        let next = match (wish, status) {
            (Wish::Run, Status::Paused) => Status::Queued,
            (Wish::Pause, Status::Running) => Status::Pausing,
            (Wish::Pause, Status::Queued) => Status::Paused,
            (Wish::Stop, Status::Queued | Status::Paused) => Status::Stopped,
            _ => status,
        };
        if wish != Wish::Run || next == Status::Queued {
            self.wish.store(wish as u8, Ordering::SeqCst);
        }
        self.set_status(next)?;
        Ok(next)
    }

    /// The computation ended early: the song takes the state the user asked for.
    pub fn settle(&self) -> Result<()> {
        self.set_status(match self.wish() {
            Wish::Stop => Status::Stopped,
            _ => Status::Paused,
        })
    }

    pub fn fail(&self, reason: &str) {
        self.emit(json!({"event": "error", "message": reason}));
        self.inner().record.error = Some(reason.to_owned());
        let _ = self.set_status(Status::Failed);
    }

    /// What a computation starts from.
    pub fn snapshot(&self) -> (Record, Timeline) {
        let inner = self.inner();
        (inner.record.clone(), inner.timeline.clone())
    }

    pub fn checkpoint(&self, state: &State) -> Result<()> {
        {
            let mut inner = self.inner();
            inner.record.state = state.clone();
            inner.record.cut = None;
        }
        self.save()
    }

    pub fn planned(&self, plan: Value) -> Result<()> {
        self.inner().record.plan = Some(plan.clone());
        self.emit(json!({"event": "metadata", "metadata": plan}));
        self.save()
    }

    pub fn plan(&self) -> Option<Value> {
        self.inner().record.plan.clone()
    }

    pub fn score(&self, text: &str) {
        self.emit(json!({"event": "abc", "text": text}));
    }

    /// Tell how far the current `stage` is. Only the newest value counts.
    pub fn progress(&self, stage: &str, current: usize, total: usize) {
        self.inner().progress = Some(json!({"stage": stage, "current": current, "total": total}));
    }

    /// Append samples that are final and remember the timeline that produced them.
    pub fn audio(&self, samples: &[f32], timeline: &Timeline) -> Result<()> {
        let bytes: Vec<u8> = samples
            .iter()
            .flat_map(|sample| sample.to_le_bytes())
            .collect();
        let mut file = OpenOptions::new()
            .append(true)
            .open(self.directory.join(AUDIO))?;
        file.write_all(&bytes)?;
        file.sync_data()?;
        timeline.save(&self.directory)?;
        let end = timeline.committed();
        let start = end - samples.len() / 2;
        {
            let mut inner = self.inner();
            inner.timeline = timeline.clone();
            inner.progress = None;
        }
        if end > start {
            self.emit(json!({"event": "audio", "start": start, "end": end}));
        }
        Ok(())
    }

    /// Events after `since`, a page at a time, with the current status and progress.
    pub fn events(&self, since: u64) -> Value {
        let inner = self.inner();
        let newer = inner
            .events
            .iter()
            .filter(|(sequence, _)| *sequence > since);
        let page: Vec<&Value> = newer.take(EVENT_PAGE).map(|(_, event)| event).collect();
        json!({"events": page, "status": inner.record.status, "progress": inner.progress})
    }

    /// Finished samples `start..end` as raw 32-bit float stereo.
    pub fn pcm(&self, start: usize, end: usize) -> Result<Vec<u8>> {
        let committed = self.inner().timeline.committed();
        let (start, end) = (start.min(committed), end.min(committed));
        let mut bytes = vec![0; end.saturating_sub(start) * BYTES_PER_SAMPLE];
        let mut file = File::open(self.directory.join(AUDIO))?;
        file.seek(SeekFrom::Start((start * BYTES_PER_SAMPLE) as u64))?;
        file.read_exact(&mut bytes)?;
        Ok(bytes)
    }

    /// The finished audio as a WAV file at the loudness of the official export.
    pub fn wav(&self) -> Result<Vec<u8>> {
        let committed = self.inner().timeline.committed();
        let samples = from_bytes(&self.pcm(0, committed)?);
        ensure!(!samples.is_empty(), "The song has no audio yet");
        let path = self.directory.join(WAV);
        audio::write_wav(&samples, &path)?;
        Ok(std::fs::read(path)?)
    }

    /// The record and timeline of a new take that keeps this song up to `seconds` and goes
    /// past its end with an `extension`.
    pub fn fork(
        &self,
        id: String,
        created: u64,
        seconds: f64,
        seed: u64,
        extension: Option<Extension>,
    ) -> Result<(Record, Timeline, Vec<u8>)> {
        let (mut record, timeline) = self.snapshot();
        let committed = timeline.committed();
        ensure!(
            record.state.step == Step::Music && !record.status.is_active(),
            "A retake needs a song whose music is written and that is not being computed"
        );
        ensure!(
            (0.0..=committed as f64 / SAMPLE_RATE as f64).contains(&seconds),
            "The cut is outside the finished audio"
        );
        let frame = (seconds * FRAME_RATE) as usize / 2 * 2;
        let audio = self.pcm(0, committed)?;
        let branch = timeline.fork(frame, &from_bytes(&audio))?;
        let kept = frame * SAMPLES_PER_FRAME * BYTES_PER_SAMPLE;
        record.id = id;
        record.created = created;
        record.status = Status::Queued;
        record.request.song.seed = seed;
        record.cut = Some(frame);
        record.error = None;
        record.extends = None;
        if let Some(extension) = extension {
            record.extend(committed / SAMPLES_PER_FRAME, extension)?;
        }
        Ok((record, branch, audio[..kept].to_vec()))
    }

    /// The record of this song's written music for another rendering with `steps`. The music is
    /// complete, so nothing is written again.
    pub fn rerender(&self, id: String, created: u64, steps: u32) -> Result<Record> {
        let (record, _) = self.snapshot();
        ensure!(
            record.status == Status::Complete && record.state.complete,
            "Only a complete song can be rendered again"
        );
        Ok(Record {
            id,
            created,
            status: Status::Queued,
            request: record.request.rerendered(steps)?,
            ..record
        })
    }

    pub fn remove(&self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}
