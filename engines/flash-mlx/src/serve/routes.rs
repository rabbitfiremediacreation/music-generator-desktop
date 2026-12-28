//! What each route of the service does.

use super::{
    session::{Session, Setup, Status, Wish},
    store::Store,
    worker::{Job, Readiness, Worker},
    Arguments,
};
use crate::{model::lora::Source, Request};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{channel, Sender},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};

pub const NAME: &str = "flash-mlx";
const VERSION: &str = env!("CARGO_PKG_VERSION");
/// How long a closing service waits for the running song to save its state.
const CLOSE_TIMEOUT: Duration = Duration::from_secs(8);

pub enum Reply {
    Json(u16, Value),
    Bytes(Vec<u8>),
}

impl Reply {
    pub fn refusal(status: u16, reason: &str) -> Self {
        Self::Json(status, json!({"error": reason}))
    }

    fn of(result: Result<Value>) -> Self {
        match result {
            Ok(value) => Self::Json(200, value),
            Err(error) => Self::refusal(400, &format!("{error:#}")),
        }
    }

    fn bytes(result: Result<Vec<u8>>) -> Self {
        result.map_or_else(
            |error| Self::refusal(400, &format!("{error:#}")),
            Self::Bytes,
        )
    }
}

pub struct Service {
    models: PathBuf,
    out: PathBuf,
    bits: i32,
    setup: Setup,
    low_vram: bool,
    store: Store,
    readiness: Arc<Readiness>,
    jobs: Mutex<Sender<Job>>,
    closing: AtomicBool,
}

fn described(session: &Session) -> Value {
    json!({"id": session.id, "status": session.status(), "seed": session.seed()})
}

/// The value of `name` in a query such as `start=0&end=48000`.
fn parameter(query: &str, name: &str) -> Option<usize> {
    let pairs = query.split('&').filter_map(|pair| pair.split_once('='));
    let mut values = pairs.filter(|(key, _)| *key == name);
    values.next().and_then(|(_, value)| value.parse().ok())
}

impl Service {
    /// Take over the saved songs and start the thread that owns the models.
    pub fn open(arguments: &Arguments) -> Result<Self> {
        let store = Store::open(arguments.out.clone())?;
        let lora = arguments.lora.clone();
        let lora = lora
            .map(|(file, scale)| Source::open(file, scale))
            .transpose()?;
        let setup = Setup {
            lora: lora.as_ref().map(|source| source.identity.clone()),
            dit_precision: arguments.dit_precision,
        };
        let readiness = Arc::new(Readiness::default());
        let (jobs, queue) = channel();
        let worker = Worker {
            models: arguments.models.clone(),
            bits: arguments.bits,
            lora,
            dit_precision: arguments.dit_precision,
            low_vram: arguments.low_vram,
            readiness: readiness.clone(),
        };
        std::thread::Builder::new()
            .name("models".into())
            .spawn(move || worker.run(queue))?;
        Ok(Self {
            models: arguments.models.clone(),
            out: arguments.out.clone(),
            bits: arguments.bits,
            setup,
            low_vram: arguments.low_vram,
            store,
            readiness,
            jobs: Mutex::new(jobs),
            closing: AtomicBool::new(false),
        })
    }

    fn enqueue(&self, job: Job) -> Result<()> {
        let jobs = self
            .jobs
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        jobs.send(job).ok().context("The models thread ended")
    }

    pub fn is_closing(&self) -> bool {
        self.closing.load(Ordering::SeqCst)
    }

    /// Pause what is being computed, so that it continues after the next start.
    pub fn close(&self) {
        let deadline = Instant::now() + CLOSE_TIMEOUT;
        for session in self.store.active() {
            let _ = session.ask(Wish::Pause);
        }
        while !self.store.active().is_empty() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    pub fn answer(&self, get: bool, url: &str, body: &[u8]) -> Reply {
        let (path, query) = url.split_once('?').unwrap_or((url, ""));
        let parts: Vec<&str> = path.trim_matches('/').split('/').collect();
        match (get, parts.as_slice()) {
            (true, ["api", "identity"]) => {
                Reply::Json(200, json!({"service": NAME, "version": VERSION}))
            }
            (true, ["api", "service", "config"]) => {
                Reply::Json(200, json!({"out": self.out, "models": self.models}))
            }
            (true, ["api", "info"]) => Reply::Json(200, self.info()),
            (false, ["api", "model", "wake"]) => {
                Reply::of(self.enqueue(Job::Wake).map(|()| self.info()))
            }
            (false, ["api", "shutdown"]) => {
                self.closing.store(true, Ordering::SeqCst);
                Reply::Json(200, json!({}))
            }
            (false, ["api", "sessions"]) => Reply::of(self.create(body)),
            (true, ["api", "sessions"]) => {
                let sessions: Vec<Value> = self
                    .store
                    .recent()
                    .iter()
                    .map(|session| described(session))
                    .collect();
                Reply::Json(200, json!({"sessions": sessions}))
            }
            (false, ["api", "library"]) => Reply::of(self.delete(body)),
            (_, ["api", "sessions", id, rest @ ..]) => match self.store.get(id) {
                Some(session) => self.song(get, &session, rest, query, body),
                None => Reply::refusal(404, "Unknown song"),
            },
            _ => Reply::refusal(404, "Unknown route"),
        }
    }

    fn info(&self) -> Value {
        json!({
            "lora": self.setup.lora,
            "dit_precision": self.setup.dit_precision,
            "low_vram": self.low_vram,
            "readiness": self.readiness.name(),
            "lm_backend": "mlx",
            "flash_precision": format!("{}-bit", self.bits),
            "audio_backend": "mlx",
            "audio_device": "gpu",
        })
    }

    fn song(
        &self,
        get: bool,
        session: &Arc<Session>,
        rest: &[&str],
        query: &str,
        body: &[u8],
    ) -> Reply {
        let number = |name| parameter(query, name).unwrap_or(0);
        match (get, rest) {
            (true, []) => Reply::Json(200, described(session)),
            (true, ["events"]) => Reply::Json(200, session.events(number("since") as u64)),
            (true, ["pcm"]) => Reply::bytes(session.pcm(number("start"), number("end"))),
            (true, ["wav"]) => Reply::bytes(session.wav()),
            (false, ["pause"]) => Reply::of(self.ask(session, Wish::Pause)),
            (false, ["stop"]) => Reply::of(self.ask(session, Wish::Stop)),
            (false, ["resume"]) => Reply::of(self.ask(session, Wish::Run)),
            (false, ["retake"]) => Reply::of(self.retake(session, body)),
            (false, ["rerender"]) => Reply::of(self.rerender(session, body)),
            _ => Reply::refusal(404, "Unknown route"),
        }
    }

    fn start(&self, session: Arc<Session>) -> Result<Value> {
        let described = described(&session);
        self.enqueue(Job::Run(session))?;
        Ok(described)
    }

    fn create(&self, body: &[u8]) -> Result<Value> {
        let request: Request = serde_json::from_slice(body)?;
        self.start(self.store.create(request.prepared()?, self.setup.clone())?)
    }

    /// What is made with one adapter and precision cannot go on with others.
    fn ensure_same_setup(&self, session: &Session) -> Result<()> {
        ensure!(
            session.setup() == self.setup,
            "Select the original LoRA, strength and DiT precision before continuing this song"
        );
        Ok(())
    }

    fn retake(&self, source: &Session, body: &[u8]) -> Result<Value> {
        self.ensure_same_setup(source)?;
        let body: Value = serde_json::from_slice(body)?;
        let seconds = body["seconds"]
            .as_f64()
            .context("A retake needs its position")?;
        let seed = body["seed"].as_u64().context("A retake needs a seed")?;
        let extension = serde_json::from_value(body["extend"].clone())?;
        self.start(self.store.retake(&source.id, seconds, seed, extension)?)
    }

    fn rerender(&self, source: &Session, body: &[u8]) -> Result<Value> {
        self.ensure_same_setup(source)?;
        let body: Value = serde_json::from_slice(body)?;
        let steps = serde_json::from_value(body["steps"].clone())?;
        self.start(self.store.rerender(source, steps)?)
    }

    fn ask(&self, session: &Arc<Session>, wish: Wish) -> Result<Value> {
        if wish == Wish::Run {
            self.ensure_same_setup(session)?;
        }
        if session.ask(wish)? == Status::Queued && wish == Wish::Run {
            return self.start(session.clone());
        }
        Ok(described(session))
    }

    /// Delete a song with its files. One that is being computed is stopped first.
    fn delete(&self, body: &[u8]) -> Result<Value> {
        let body: Value = serde_json::from_slice(body)?;
        let id = body["id"].as_str().context("Which song?")?;
        ensure!(body["action"] == "delete_song", "Unknown action");
        if let Some(session) = self.store.get(id) {
            session.ask(Wish::Stop)?;
            let deadline = Instant::now() + CLOSE_TIMEOUT;
            while session.status().is_active() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(50));
            }
            ensure!(
                !session.status().is_active(),
                "The song is still being computed"
            );
            self.store.forget(id);
            session.remove();
        }
        Ok(json!({}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_values_are_found_by_name() {
        assert_eq!(parameter("since=12&progress=1", "since"), Some(12));
        assert_eq!(parameter("start=0&end=48000", "end"), Some(48_000));
        assert_eq!(parameter("", "since"), None);
        assert_eq!(parameter("since=x", "since"), None);
    }

    /// The service on the songs in `out`. It loads no models until a song needs them.
    fn service(out: &std::path::Path, extra: &[&str]) -> Service {
        let out = out.to_str().unwrap();
        let values = [
            "--models", "missing", "--out", out, "--port", "1", "--bits", "4",
        ];
        let values = values.iter().chain(extra).map(ToString::to_string);
        Service::open(&Arguments::parse(values).unwrap()).unwrap()
    }

    #[test]
    fn a_song_does_not_go_on_with_another_precision() {
        let out = std::env::temp_dir().join(format!("flash-routes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let request = serde_json::from_value(json!({"caption": "Warm jazz", "seed": 7})).unwrap();
        let song = {
            let store = Store::open(out.clone()).unwrap();
            let session = store.create(request, Setup::default()).unwrap();
            session.ask(Wish::Pause).unwrap();
            session.id.clone()
        };
        let other = service(&out, &["--dit-precision", "8-bit", "--low-vram", "true"]);
        let info = other.info();
        assert_eq!(
            (&info["dit_precision"], &info["low_vram"]),
            (&json!("8-bit"), &json!(true))
        );
        let retake = json!({"seconds": 1.0, "seed": 9}).to_string();
        let steps = json!({"steps": 32}).to_string();
        for (action, body) in [("resume", ""), ("retake", &retake), ("rerender", &steps)] {
            let url = format!("/api/sessions/{song}/{action}");
            let Reply::Json(status, answer) = other.answer(false, &url, body.as_bytes()) else {
                panic!("Unexpected answer");
            };
            assert_eq!(status, 400);
            assert!(answer["error"].as_str().unwrap().contains("DiT precision"));
        }
        assert_eq!(other.store.get(&song).unwrap().status(), Status::Paused);
        // Low VRAM does not change what a song sounds like, so it does not bind it.
        let same = service(&out, &["--low-vram", "true"]);
        let session = same.store.get(&song).unwrap();
        assert!(same.ensure_same_setup(&session).is_ok());
        std::fs::remove_dir_all(out).unwrap();
    }
}
