//! Trainings of a dataset: start, stop, continue and remove them. The worker of the app runs one
//! at a time, in the same queue as songs and track separations.
mod curve;
pub mod desktop;
mod process;
mod recorder;
mod run;
mod snapshot;
mod store;

use super::{
    checks::{self, Check},
    comparison::{self, Sample},
    options::Options,
    trainer,
};
use crate::{
    audio_decode::blocking,
    db::Database,
    error::{message, Result},
    leftovers,
    state::AppState,
    stems::valid_id,
};
pub(crate) use run::run;
use serde::{Deserialize, Serialize};
use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

/// How long the app waits at its end for the last checkpoint. A trainer that needs longer goes on
/// alone and ends after it has saved.
const LAST_CHECKPOINT: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Queued,
    Running,
    Stopping,
    Stopped,
    Done,
    Failed,
}

/// The parts of a training, in this order.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Prepare,
    Cache,
    Train,
}

#[derive(Clone, Debug, Serialize)]
pub struct Job {
    pub id: String,
    pub dataset_id: String,
    pub trainer: String,
    pub trainer_name: String,
    /// The text of the interface about the license of the model and the adapter.
    pub license: Option<&'static str>,
    pub options: Options,
    pub status: Status,
    /// `completed` of `total` belong to this phase. A total of 0 is not known yet.
    pub phase: Option<Phase>,
    pub completed: u32,
    pub total: u32,
    pub error: Option<String>,
    /// The recording and the position of the clip the error is about.
    pub error_clip: Option<String>,
    /// The time of all runs together.
    pub seconds: f64,
    pub peak_memory_bytes: Option<u64>,
    pub created_at: String,
    pub finished_at: Option<String>,
    /// The steps with a usable adapter, in ascending order.
    pub checkpoints: Vec<u32>,
    pub losses: Vec<(u32, f64)>,
    /// The loss of the recordings that are not trained, at saved steps. Step 0 is the model without
    /// the adapter. Empty if there are none or the trainer does not measure them.
    pub held_out: Vec<(u32, f64)>,
    /// The listening comparison, empty without one.
    pub samples: Vec<Sample>,
}

/// The files of one training. Everything a trainer writes stays in here.
struct Folder(PathBuf);

impl Folder {
    fn of(root: &Path, job: &str) -> Self {
        Self(jobs(root).join(job))
    }

    fn request(&self) -> PathBuf {
        self.0.join("request.json")
    }

    fn audio(&self) -> PathBuf {
        self.0.join("audio")
    }

    fn work(&self) -> PathBuf {
        self.0.join("work")
    }

    fn checkpoints(&self) -> PathBuf {
        self.work().join(CHECKPOINTS)
    }

    fn output(&self) -> PathBuf {
        self.0.join("output")
    }

    /// Delete what only the training itself needed. The adapter and its checkpoints stay.
    fn prune(&self) {
        remove(&self.audio());
        for entry in std::fs::read_dir(self.work())
            .into_iter()
            .flatten()
            .flatten()
        {
            let path = entry.path();
            if path.ends_with(CHECKPOINTS) {
                continue;
            }
            if leftovers::is_directory(&path) {
                remove(&path);
            } else {
                leftovers::best_effort(&path, std::fs::remove_file(&path));
            }
        }
    }
}

const CHECKPOINTS: &str = "checkpoints";

pub(super) fn folder(root: &Path, job: &str) -> PathBuf {
    Folder::of(root, job).0
}

/// The trigger word a training began with. Later changes to the dataset do not count.
pub(super) fn trigger(db: &Database, job: &str) -> String {
    snapshot::trigger(&Folder::of(&db.root, job).request()).unwrap_or_default()
}

fn jobs(root: &Path) -> PathBuf {
    super::recordings(root).join("jobs")
}

/// Delete a folder, if it exists.
fn remove(folder: &Path) {
    match std::fs::remove_dir_all(folder) {
        Err(error) if error.kind() != ErrorKind::NotFound => {
            tracing::warn!(%error, "Could not remove files of a training");
        }
        _ => {}
    }
}

/// After the end of the app no training goes on by itself. Also remove what nobody needs any more.
pub(super) fn recover(db: &Database) -> Result<()> {
    db.stop_all_trainings()?;
    let known = db.training_job_states()?;
    leftovers::remove(&jobs(&db.root), |name| {
        valid_id(name) && !known.contains_key(name)
    });
    for (id, _) in known.iter().filter(|(_, status)| **status == Status::Done) {
        Folder::of(&db.root, id).prune();
    }
    Ok(())
}

/// Put a new training into the queue. Its clips are taken from the dataset once it begins.
pub fn start(state: &AppState, dataset: &str, trainer: &str, options: &Options) -> Result<String> {
    state.runtime.enqueue(|| {
        let trainer = trainer::find(trainer)?;
        let content = state.db.training_dataset(dataset)?;
        checks::new_training(state, trainer, options, &content)?.passed()?;
        state.db.add_training_job(dataset, trainer.id, options)
    })
}

/// Take a waiting training out of the queue, or let a running one save and end.
pub fn stop(state: &AppState, id: &str) -> Result<bool> {
    state
        .runtime
        .cancel_song(id, || state.db.stop_training_job(id))
}

/// Check a training of the queue. Without its own copy of the clips it still depends on the dataset.
fn check(state: &AppState, job: &Job) -> Result<Check> {
    let trainer = trainer::find(&job.trainer)?;
    if Folder::of(&state.db.root, &job.id).request().is_file() {
        let completed = job.checkpoints.last().copied().unwrap_or(0);
        return checks::started_training(state, trainer, &job.options, completed);
    }
    let dataset = state.db.training_dataset(&job.dataset_id)?;
    checks::new_training(state, trainer, &job.options, &dataset)
}

/// Continue a stopped or failed training at its last checkpoint.
pub fn resume(state: &AppState, id: &str) -> Result<()> {
    state.runtime.enqueue(|| {
        check(state, &state.db.idle_training_job(id)?)?.passed()?;
        state.db.queue_training_job(id)
    })
}

/// Train again from the first step with the same clips and options. The cache is kept, but the
/// comparison goes with the checkpoints it was made with.
pub fn restart(state: &AppState, id: &str) -> Result<()> {
    state.runtime.enqueue(|| {
        let mut job = state.db.idle_training_job(id)?;
        job.checkpoints.clear();
        check(state, &job)?.passed()?;
        let folder = Folder::of(&state.db.root, id);
        remove(&folder.checkpoints());
        remove(&folder.output());
        state.db.reset_training_job(id)?;
        state.db.queue_training_job(id)
    })?;
    comparison::delete(state, id)
}

/// Delete a training with its adapter, checkpoints and comparison, unless it is running.
/// Adapters that were taken over stay.
pub async fn delete(state: &AppState, id: &str) -> Result<()> {
    let samples = state.db.delete_training_job(id)?;
    comparison::abandon(state, &samples);
    delete_folders(state, vec![id.into()]).await
}

pub(super) async fn delete_folders(state: &AppState, ids: Vec<String>) -> Result<()> {
    let root = state.db.root.clone();
    blocking(move || {
        ids.iter().for_each(|id| remove(&Folder::of(&root, id).0));
        Ok(())
    })
    .await
}

/// The folder with the adapter of a checkpoint, or with the finished adapter without a `step`.
pub fn adapter(db: &Database, job: &str, step: Option<u32>) -> Result<PathBuf> {
    let folder = Folder::of(&db.root, job);
    let adapter = match step {
        Some(step) => folder
            .checkpoints()
            .join(db.training_checkpoint(job, step)?),
        None if db.training_job(job)?.status == Status::Done => folder.output(),
        None => return Err(message("training_adapter_missing")),
    };
    if !adapter.is_dir() {
        return Err(message("training_adapter_missing"));
    }
    Ok(adapter)
}

/// Give a stopped trainer the time to report its last checkpoint before the app is gone.
pub(crate) fn wait_for_last_checkpoint(state: &AppState) {
    let started = Instant::now();
    while state.db.is_training().unwrap_or(false) && started.elapsed() < LAST_CHECKPOINT {
        std::thread::sleep(Duration::from_millis(50));
    }
}
