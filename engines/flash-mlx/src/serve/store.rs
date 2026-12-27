//! The songs of the service, in the folder the app gave it.

use super::session::{Extension, Record, Session, Setup, Status};
use crate::{stages::State, timeline::Timeline, Request};
use anyhow::{Context, Result};
use std::{
    collections::HashMap,
    io::Read,
    path::PathBuf,
    sync::{Arc, Mutex, MutexGuard},
    time::{SystemTime, UNIX_EPOCH},
};

/// The app looks for a song's files below this folder before it offers a retake.
const VERSIONS: &str = "versions";

pub struct Store {
    root: PathBuf,
    sessions: Mutex<HashMap<String, Arc<Session>>>,
}

fn now() -> u64 {
    let elapsed = SystemTime::now().duration_since(UNIX_EPOCH);
    elapsed.map_or(0, |elapsed| elapsed.as_secs())
}

/// 32 hexadecimal digits from the system's random source.
fn new_id() -> Result<String> {
    let mut bytes = [0u8; 16];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

impl Store {
    /// Open the folder and take over the songs saved in it. Damaged ones are left alone.
    pub fn open(root: PathBuf) -> Result<Self> {
        let folder = root.join(VERSIONS);
        std::fs::create_dir_all(&folder)?;
        let mut sessions = HashMap::new();
        for entry in std::fs::read_dir(&folder)? {
            if let Ok(session) = Session::load(entry?.path()) {
                sessions.insert(session.id.clone(), Arc::new(session));
            }
        }
        Ok(Self {
            root,
            sessions: Mutex::new(sessions),
        })
    }

    fn sessions(&self) -> MutexGuard<'_, HashMap<String, Arc<Session>>> {
        self.sessions
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn add(&self, record: Record, timeline: Timeline, audio: &[u8]) -> Result<Arc<Session>> {
        let directory = self.root.join(VERSIONS).join(&record.id);
        let session = Arc::new(Session::create(directory, record, timeline, audio)?);
        self.sessions().insert(session.id.clone(), session.clone());
        Ok(session)
    }

    /// A new song, made with the `setup` of the service.
    pub fn create(&self, request: Request, setup: Setup) -> Result<Arc<Session>> {
        let record = Record {
            id: new_id()?,
            status: Status::Queued,
            created: now(),
            request,
            setup,
            state: State::default(),
            cut: None,
            extends: None,
            plan: None,
            error: None,
        };
        self.add(record, Timeline::default(), &[])
    }

    /// A new take of `source` that keeps its first `seconds`, longer with an `extension`.
    pub fn retake(
        &self,
        source: &str,
        seconds: f64,
        seed: u64,
        extension: Option<Extension>,
    ) -> Result<Arc<Session>> {
        let source = self.get(source).context("The song to retake is gone")?;
        let (record, timeline, audio) = source.fork(new_id()?, now(), seconds, seed, extension)?;
        self.add(record, timeline, &audio)
    }

    /// The music of `source` as a new song that is rendered with other `steps`.
    pub fn rerender(&self, source: &Session, steps: u32) -> Result<Arc<Session>> {
        let record = source.rerender(new_id()?, now(), steps)?;
        self.add(record, Timeline::default(), &[])
    }

    pub fn get(&self, id: &str) -> Option<Arc<Session>> {
        self.sessions().get(id).cloned()
    }

    /// Newest first.
    pub fn recent(&self) -> Vec<Arc<Session>> {
        let mut sessions: Vec<_> = self.sessions().values().cloned().collect();
        sessions.sort_by_key(|session| std::cmp::Reverse(session.created()));
        sessions
    }

    pub fn active(&self) -> Vec<Arc<Session>> {
        let sessions = self.recent().into_iter();
        sessions
            .filter(|session| session.status().is_active())
            .collect()
    }

    pub fn forget(&self, id: &str) -> Option<Arc<Session>> {
        self.sessions().remove(id)
    }
}

#[cfg(test)]
mod tests {
    use super::super::session::Wish;
    use super::*;
    use crate::{
        model::{decoder::SAMPLES_PER_FRAME, lora::Identity, precision::DitPrecision},
        stages::Step,
    };
    use serde_json::json;
    use tempfile::TempDir;

    fn request() -> Request {
        serde_json::from_value(json!({"caption": "Warm jazz", "seed": 7})).unwrap()
    }

    /// A folder of its own for one test, removed when the guard is dropped, also after a panic.
    /// Create it before the stores in it, so that it outlives them.
    fn folder(name: &str) -> TempDir {
        let prefix = format!("flash-store-{name}-");
        tempfile::Builder::new().prefix(&prefix).tempdir().unwrap()
    }

    fn open(root: &TempDir) -> Store {
        Store::open(root.path().to_path_buf()).unwrap()
    }

    /// The step between two test samples, small enough for the song to stay in range.
    const STEP: f32 = 1.0 / (1 << 22) as f32;

    /// A song with two windows of rendered audio whose samples count up in `STEP`s.
    fn rendered(store: &Store) -> Arc<Session> {
        let session = store.create(request(), Setup::default()).unwrap();
        let (mut record, mut timeline) = session.snapshot();
        record.state.step = Step::Music;
        record.state.music = vec![0; 1280];
        record.state.ids = (0..1280).flat_map(|code| [5, 100 + code]).collect();
        session.checkpoint(&record.state).unwrap();
        for available in [768, 1280] {
            let window = timeline.next(available, available == 1280, 16).unwrap();
            let frames = window.end - window.start;
            let from = timeline.decode_from(&window);
            let mut latent = vec![0.0; frames * 128];
            latent[..window.overlap * 128].copy_from_slice(timeline.overlap(&window));
            let first = window.start * SAMPLES_PER_FRAME + from;
            let audio = (0..frames * SAMPLES_PER_FRAME - from)
                .flat_map(|sample| [(first + sample) as f32 * STEP; 2])
                .collect();
            let stable = timeline.accept(&window, &latent, audio).unwrap();
            session.audio(&stable, &timeline).unwrap();
        }
        session
    }

    #[test]
    fn a_song_is_paused_resumed_and_stopped_by_what_the_user_asks() {
        let root = folder("wish");
        let store = open(&root);
        let session = store.create(request(), Setup::default()).unwrap();
        assert_eq!(session.ask(Wish::Pause).unwrap(), Status::Paused);
        assert_eq!(session.ask(Wish::Run).unwrap(), Status::Queued);
        assert_eq!(session.wish(), Wish::Run);
        session.set_status(Status::Running).unwrap();
        assert_eq!(session.ask(Wish::Pause).unwrap(), Status::Pausing);
        session.settle().unwrap();
        assert_eq!(session.status(), Status::Paused);
        assert_eq!(session.ask(Wish::Stop).unwrap(), Status::Stopped);
        assert_eq!(session.ask(Wish::Run).unwrap(), Status::Stopped);
        assert_eq!(store.recent().len(), 1);
        assert!(store.active().is_empty());
    }

    #[test]
    fn audio_is_served_by_position_and_events_by_sequence() {
        let root = folder("audio");
        let store = open(&root);
        let session = rendered(&store);
        let total = 1280 * SAMPLES_PER_FRAME;
        let bytes = session.pcm(10, 12).unwrap();
        assert_eq!(
            crate::timeline::from_bytes(&bytes),
            [10.0, 10.0, 11.0, 11.0].map(|sample| sample * STEP)
        );
        assert_eq!(session.pcm(total - 1, total + 50).unwrap().len(), 8);
        session.score("K:C\nC");
        session.score("K:C\nCD|");
        let page = session.events(0);
        let events = page["events"].as_array().unwrap();
        let kinds: Vec<_> = events
            .iter()
            .map(|event| event["event"].as_str().unwrap())
            .collect();
        assert_eq!(kinds, ["audio", "audio", "abc"]);
        assert_eq!(
            (events[1]["end"].as_u64(), &events[2]["text"]),
            (Some(total as u64), &json!("K:C\nCD|"))
        );
        let last = events[2]["seq"].as_u64().unwrap();
        assert!(session.events(last)["events"]
            .as_array()
            .unwrap()
            .is_empty());
        assert_eq!(&session.wav().unwrap()[..4], b"RIFF");
    }

    #[test]
    fn progress_is_live_and_ends_with_its_audio_or_status() {
        let root = folder("progress");
        let store = open(&root);
        let session = rendered(&store);
        assert!(session.events(0)["progress"].is_null());
        session.progress("dit", 3, 100);
        let page = session.events(99);
        assert_eq!(
            page["progress"],
            json!({"stage": "dit", "current": 3, "total": 100})
        );
        assert!(page["events"].as_array().unwrap().is_empty());
        session.audio(&[], &session.snapshot().1).unwrap();
        assert!(session.events(0)["progress"].is_null());
        session.progress("music", 5, 10);
        session.set_status(Status::Pausing).unwrap();
        assert!(session.events(0)["progress"].is_null());
    }

    #[test]
    fn a_restart_pauses_what_was_running_and_keeps_its_audio() {
        let root = folder("restart");
        let id = {
            let store = open(&root);
            let session = rendered(&store);
            session.set_status(Status::Running).unwrap();
            session.id.clone()
        };
        let store = open(&root);
        let session = store.get(&id).unwrap();
        assert_eq!(session.status(), Status::Paused);
        let (record, timeline) = session.snapshot();
        assert_eq!((record.state.music.len(), timeline.frames()), (1280, 1280));
        let events = session.events(0);
        assert_eq!(events["events"][0]["end"], json!(1280 * SAMPLES_PER_FRAME));
        assert_eq!(
            (events["status"].as_str(), session.seed()),
            (Some("paused"), 7)
        );
    }

    #[test]
    fn a_song_and_its_retakes_remember_their_setup() {
        let root = folder("setup");
        let setup = Setup {
            lora: Some(Identity {
                sha256: "a1".into(),
                scale: 0.15,
            }),
            dit_precision: DitPrecision::Bits4,
        };
        let id = {
            let store = open(&root);
            let plain = store.create(request(), Setup::default()).unwrap();
            let saved = root
                .path()
                .join(VERSIONS)
                .join(&plain.id)
                .join("session.json");
            let saved = std::fs::read_to_string(saved).unwrap();
            assert!(
                !saved.contains("lora") && !saved.contains("dit_precision"),
                "songs with the defaults stay as they were"
            );
            let song = store.create(request(), setup.clone()).unwrap();
            song.id.clone()
        };
        let store = open(&root);
        assert!(store
            .recent()
            .iter()
            .any(|session| session.setup() == Setup::default()));
        let session = store.get(&id).unwrap();
        assert_eq!(session.setup(), setup);
        let (mut record, _) = session.snapshot();
        record.state.step = Step::Music;
        session.checkpoint(&record.state).unwrap();
        let take = store.retake(&id, 0.0, 9, None).unwrap();
        assert_eq!(take.setup(), setup);
    }

    #[test]
    fn a_retake_keeps_the_song_up_to_an_even_frame_and_takes_a_new_seed() {
        let root = folder("retake");
        let store = open(&root);
        let source = rendered(&store);
        assert!(
            store.retake(&source.id, 10.0, 9, None).is_err(),
            "the source is still queued"
        );
        source.set_status(Status::Complete).unwrap();
        assert!(store.retake(&source.id, 99.0, 9, None).is_err());
        assert!(store.retake("missing", 1.0, 9, None).is_err());
        // 10.05 s are 251 frames; the cut moves to the even frame before it.
        let take = store.retake(&source.id, 10.05, 9, None).unwrap();
        let (mut record, timeline) = take.snapshot();
        let kept = 250 * SAMPLES_PER_FRAME;
        assert_eq!(
            (record.cut, record.status, take.seed()),
            (Some(250), Status::Queued, 9)
        );
        assert_eq!((timeline.frames(), timeline.committed()), (250, kept));
        assert_eq!(take.pcm(0, usize::MAX).unwrap().len(), kept * 8);
        let window = timeline.next(1280, true, 16).unwrap();
        assert_eq!((window.start, window.end, window.redo), (0, 768, 0));
        record.state.rewind(250, 100..40_000).unwrap();
        assert_eq!(
            (record.state.ids.len(), record.state.music.len()),
            (500, 250)
        );
        assert!(!record.state.complete);
        assert_eq!(source.snapshot().1.frames(), 1280);
    }

    #[test]
    fn another_rendering_keeps_the_written_music_and_changes_only_how_it_is_rendered() {
        let root = folder("rerender");
        let store = open(&root);
        let source = rendered(&store);
        source.planned(json!({"duration": 51.2})).unwrap();
        let mut state = source.snapshot().0.state;
        state.score = Some("X:1\n".into());
        source.checkpoint(&state).unwrap();
        source.set_status(Status::Complete).unwrap();
        assert!(
            store.rerender(&source, 32).is_err(),
            "its music is not complete"
        );
        state.complete = true;
        state.music = (0..1280).collect();
        source.checkpoint(&state).unwrap();
        source.set_status(Status::Stopped).unwrap();
        assert!(store.rerender(&source, 32).is_err(), "it was stopped");
        source.set_status(Status::Complete).unwrap();
        assert!(store.rerender(&source, 0).is_err());

        let again = store.rerender(&source, 32).unwrap();
        let ((old, _), (new, timeline)) = (source.snapshot(), again.snapshot());
        let json = |value: &State| serde_json::to_value(value).unwrap();
        assert_eq!(json(&new.state), json(&old.state));
        assert_eq!((&new.plan, again.seed()), (&old.plan, source.seed()));
        assert_eq!((new.status, timeline.is_empty()), (Status::Queued, true));
        assert_eq!(
            (new.request.sampler().steps, new.request.streaming),
            (32, false)
        );
        assert_eq!(
            (old.request.sampler().steps, old.request.streaming),
            (16, true)
        );
        let events = again.events(0)["events"].as_array().unwrap().clone();
        let kinds: Vec<_> = events.iter().map(|event| &event["event"]).collect();
        assert_eq!(kinds, ["metadata", "abc_final"]);
    }

    #[test]
    fn an_extension_changes_length_and_text_but_not_the_kept_audio() {
        let root = folder("extension");
        let store = open(&root);
        let source = rendered(&store);
        source.planned(json!({"duration": 51.2})).unwrap();
        source.set_status(Status::Complete).unwrap();
        let extension = |duration| {
            Some(Extension {
                duration,
                lyrics: Some("[Verse]\nMore".into()),
            })
        };
        // The song has 51.2 s: past the cut is not enough.
        assert!(store.retake(&source.id, 50.0, 9, extension(51.2)).is_err());
        assert!(store.retake(&source.id, 50.0, 9, extension(601.0)).is_err());
        let take = store.retake(&source.id, 50.0, 9, extension(80.0)).unwrap();
        let (mut record, timeline) = take.snapshot();
        assert_eq!((record.cut, record.extends), (Some(1250), Some(1280)));
        assert_eq!(record.request.song.given.duration, Some(80.0));
        assert_eq!(record.request.song.lyrics, "[Verse]\nMore");
        assert_eq!(record.plan, Some(json!({"duration": 80.0})));
        let kept = 1250 * SAMPLES_PER_FRAME;
        assert_eq!(timeline.committed(), kept);
        assert_eq!(
            take.pcm(0, usize::MAX).unwrap(),
            source.pcm(0, kept).unwrap()
        );
        assert!(record.ensure_extended(&record.state).is_err());
        record.state.music.push(0);
        assert!(record.ensure_extended(&record.state).is_ok());
        record.state.music.truncate(1250);
        take.checkpoint(&record.state).unwrap();
        take.set_status(Status::Complete).unwrap();
        assert_eq!(take.snapshot().0.extends, Some(1280));
        let retake = store.retake(&take.id, 10.0, 9, None).unwrap();
        assert_eq!(retake.snapshot().0.extends, None);
    }

    #[test]
    fn an_extension_is_refused_when_its_text_does_not_fit_beside_the_kept_description() {
        let root = folder("kept-description");
        let store = open(&root);
        let source = rendered(&store);
        let (mut record, timeline) = source.snapshot();
        record.request.song.plan_caption = Some("p".repeat(1000));
        record.request.song.plan_caption_prompt = true;
        record.status = Status::Complete;
        let audio = source.pcm(0, usize::MAX).unwrap();
        let directory = root.path().join("source");
        let song = Session::create(directory, record, timeline, &audio).unwrap();
        let extension = |lyrics: usize| {
            Some(Extension {
                duration: 80.0,
                lyrics: Some("x".repeat(lyrics)),
            })
        };
        let refusal = |session: &Session, lyrics| {
            let take = session.fork("take".into(), 0, 50.0, 9, extension(lyrics));
            take.err().map(|error| error.to_string())
        };
        let reason = "The description and lyrics must fit 4096 characters with their headings";
        assert_eq!(refusal(&song, 3500).as_deref(), Some(reason));
        assert_eq!(refusal(&song, 3000), None);

        let (mut record, timeline, audio) = song
            .fork("take".into(), 0, 50.0, 9, extension(3000))
            .unwrap();
        record.status = Status::Complete;
        let directory = root.path().join("take");
        let extended = Session::create(directory, record, timeline, &audio).unwrap();
        assert_eq!(refusal(&extended, 3500).as_deref(), Some(reason));
    }

    #[test]
    fn an_extension_does_not_pass_on_the_old_score() {
        let root = folder("old-score");
        let store = open(&root);
        let source = rendered(&store);
        let mut state = source.snapshot().0.state;
        state.score = Some("X:1\n".into());
        source.checkpoint(&state).unwrap();
        source.set_status(Status::Complete).unwrap();
        let scores = |extension| {
            let take = store.retake(&source.id, 50.0, 9, extension).unwrap();
            let events = take.events(0)["events"].as_array().unwrap().clone();
            let scores = events.iter().filter(|event| event["event"] == "abc_final");
            scores.count()
        };
        assert_eq!(scores(None), 1);
        assert_eq!(
            scores(Some(Extension {
                duration: 80.0,
                lyrics: None
            })),
            0
        );
    }
}
