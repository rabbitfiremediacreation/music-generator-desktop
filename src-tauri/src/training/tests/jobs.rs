mod checks;
mod comparison;
mod complete;
mod lifecycle;
mod outcomes;
mod reference;

use super::*;
use crate::{
    error::Result,
    runtime::{JobProgress, OperationKind},
    stems::jobs::Work,
    training::{
        computer::Computer,
        jobs::{self, Job, Status},
        options::{Length, Options},
        trainer::{Installation, Trainer, TRAINERS},
    },
};
use std::{
    os::unix::fs::PermissionsExt,
    sync::{Arc, Mutex},
    time::Duration,
};

/// The beginning of every stand-in for a trainer. It speaks the protocol with `say`.
const PRELUDE: &str = r#"#!/bin/sh
request=$2
field() { sed -n "s/.*\"$1\":\"\([^\"]*\)\".*/\1/p" "$request"; }
work=$(field work)
output=$(field output)
say() { printf '%s\n' "$1"; }
progress() { say "{\"type\":\"progress\",\"phase\":\"$1\",\"completed\":$2,\"total\":$3}"; }
loss() { say "{\"type\":\"progress\",\"phase\":\"train\",\"completed\":$1,\"total\":100,\"loss\":$2}"; }
adapter() { mkdir -p "$1"; echo weights > "$1/adapter_model.safetensors"; echo '{}' > "$1/adapter_config.json"; }
checkpoint() {
  adapter "$work/checkpoints/step-$1"
  say "{\"type\":\"checkpoint\",\"step\":$1,\"folder\":\"$work/checkpoints/step-$1\"}"
}
held_out() { say "{\"type\":\"held_out\",\"step\":$1,\"loss\":$2}"; }
result() {
  adapter "$output"
  say "{\"type\":\"result\",\"weights\":\"$output/adapter_model.safetensors\",\"config\":\"$output/adapter_config.json\",\"peak_memory_bytes\":4500000000,\"seconds\":1}"
}
wait_for_stop() { cat > /dev/null; }
"#;

/// A complete training from the first to the last event.
const COMPLETE: &str = r#"
progress prepare 1 1
mkdir -p "$work/cache"; echo latents > "$work/cache/clip"; echo captions > "$work/prompts.json"
progress cache 1 1
progress train 0 100
loss 1 0.8
loss 2 0.6
checkpoint 50
loss 100 0.4
checkpoint 100
result
"#;

/// The properties of a computer, which a test can change while a job is waiting.
#[derive(Clone)]
struct Bench {
    installation: Option<Installation>,
    memory: u64,
    free: u64,
}

struct TestComputer(Arc<Mutex<Bench>>);

impl Computer for TestComputer {
    fn installation(&self, _: &AppState, _: &Trainer) -> Option<Installation> {
        self.0.lock().unwrap().installation.clone()
    }

    fn memory(&self) -> u64 {
        self.0.lock().unwrap().memory
    }

    fn free_space(&self, _: &Path) -> Result<u64> {
        Ok(self.0.lock().unwrap().free)
    }
}

/// A ready dataset and a computer with a stand-in for a trainer.
struct Lab {
    studio: Studio,
    bench: Arc<Mutex<Bench>>,
}

impl Lab {
    async fn new(script: &str) -> Self {
        let studio = Studio::ready(2, 1).await;
        let program = studio.root.path().join("stand-in");
        let base = studio.root.path().join("base");
        std::fs::create_dir(&base).unwrap();
        let lab = Self::with(
            studio,
            Installation {
                program,
                base,
                missing: Vec::new(),
            },
        );
        lab.trainer(script);
        lab
    }

    fn with(mut studio: Studio, installation: Installation) -> Self {
        let bench = Arc::new(Mutex::new(Bench {
            installation: Some(installation),
            memory: 64 << 30,
            free: 500 << 30,
        }));
        studio.state.training_computer = Box::new(TestComputer(bench.clone()));
        studio.state.runtime.set_configured(true);
        Self { studio, bench }
    }

    /// Replace the program by another script.
    fn trainer(&self, script: &str) {
        let program = self.bench().installation.unwrap().program;
        // A new file, because a program that still runs cannot be written.
        let draft = program.with_extension("draft");
        std::fs::write(&draft, format!("{PRELUDE}{script}")).unwrap();
        std::fs::set_permissions(&draft, PermissionsExt::from_mode(0o755)).unwrap();
        std::fs::rename(draft, program).unwrap();
    }

    fn move_weights(&self, base: PathBuf) {
        let mut bench = self.bench.lock().unwrap();
        bench.installation.as_mut().unwrap().base = base;
    }

    fn bench(&self) -> Bench {
        self.bench.lock().unwrap().clone()
    }

    fn state(&self) -> &AppState {
        &self.studio.state
    }

    fn db(&self) -> &Database {
        self.studio.db()
    }

    fn start(&self) -> Result<String> {
        jobs::start(self.state(), &self.studio.dataset, "ace-step", &options())
    }

    /// Run the next job of the queue like the worker does, and return the shown progress.
    async fn work(&self) -> Vec<JobProgress> {
        let shown = Mutex::new(Vec::new());
        let runtime = &self.state().runtime;
        let operation = runtime.begin(OperationKind::Generation).await.unwrap();
        let Some(Work::Train(id)) = self.db().claim_work().unwrap() else {
            panic!("no training was waiting");
        };
        operation.start_private(&id);
        let notify = |progress| shown.lock().unwrap().extend(progress);
        jobs::run(self.state(), &id, &operation, notify).await;
        shown.into_inner().unwrap()
    }

    /// Work until the running trainer reports a phase, then stop it.
    async fn work_and_stop(&self, id: &str) {
        let stop = async {
            while self.job(id).phase != Some(jobs::Phase::Train) {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            assert!(jobs::stop(self.state(), id).unwrap());
            assert_eq!(self.job(id).status, Status::Stopping);
        };
        tokio::join!(self.work(), stop);
    }

    async fn trained(&self) -> Job {
        let id = self.start().unwrap();
        self.work().await;
        self.job(&id)
    }

    fn job(&self, id: &str) -> Job {
        self.db().training_job(id).unwrap()
    }

    fn folder(&self, id: &str) -> PathBuf {
        self.db().root.join("training/jobs").join(id)
    }

    fn request(&self, id: &str) -> Vec<u8> {
        std::fs::read(self.folder(id).join("request.json")).unwrap()
    }
}

fn options() -> Options {
    Options {
        steps: 100,
        ..Length::Short.options(&TRAINERS[0], 2)
    }
}
