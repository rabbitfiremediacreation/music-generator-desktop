//! One run of a training, from the checks to its end.
use super::{
    process::{self, Adapter, Failure, Outcome},
    recorder::Recorder,
    snapshot,
    store::Ending,
    Folder, Job, Phase, Status,
};
use crate::{
    audio_decode::blocking,
    error::{message, Error, Result},
    runtime::{JobProgress, Operation},
    state::AppState,
    training::trainer::{self, Installation},
};
use std::{
    fs::File,
    path::Path,
    time::{Duration, Instant},
};
use tokio_util::sync::CancellationToken;

/// Every code of the trainers. The interface has a text for each of them.
const CODES: [&str; 10] = [
    "invalid_request",
    "base_missing",
    "base_mismatch",
    "audio_unreadable",
    "audio_too_long",
    "checkpoint_mismatch",
    "accelerator_missing",
    "out_of_memory",
    "training_diverged",
    "training_failed",
];

/// Run a training of the queue. `notify` hears about every change and gets live progress.
pub(crate) async fn run(
    state: &AppState,
    id: &str,
    operation: &Operation,
    notify: impl Fn(Option<JobProgress>),
) {
    let started = Instant::now();
    let outcome = match state.db.training_job(id) {
        Ok(job) if job.status == Status::Running => train(state, &job, operation, &notify).await,
        Ok(_) => Ok(Outcome::Stopped),
        Err(error) => Err(error),
    };
    let ending = Ending {
        seconds: started.elapsed().as_secs_f64(),
        ..ending(state, id, outcome)
    };
    match state.db.finish_training_job(id, &ending) {
        Ok(()) if ending.status == Status::Done => Folder::of(&state.db.root, id).prune(),
        Ok(()) => {}
        Err(error) => tracing::error!(%error, "Could not store the end of a training"),
    }
    notify(None);
}

async fn train(
    state: &AppState,
    job: &Job,
    operation: &Operation,
    notify: &impl Fn(Option<JobProgress>),
) -> Result<Outcome> {
    let (db, stop) = (&state.db, operation.cancellation());
    let steps = job.options.steps;
    let mut recorder = Recorder::new(db, &job.id, steps, operation, notify);
    recorder.show(Phase::Prepare, 0, 0)?;
    let installation = prepare(state, job, &stop).await?;
    // The graphics memory belongs to the training from here on.
    state.stop_engine();
    let folder = Folder::of(&db.root, &job.id);
    let log = open_log(&db.root, &stop).await?;
    let outcome = process::train(&installation, &folder.request(), log, &stop, &mut recorder)
        .await
        .map_err(|error| {
            tracing::warn!(%error, "Could not run a trainer");
            message(text("training_failed"))
        })?;
    match &outcome {
        Outcome::Trained(adapter) if !is_complete(adapter, &folder) => {
            Err(message(text("training_failed")))
        }
        _ => Ok(outcome),
    }
}

/// Check again what may have changed while the job was waiting. The first run also copies the
/// clips, which checks the dataset itself once more.
async fn prepare(state: &AppState, job: &Job, stop: &CancellationToken) -> Result<Installation> {
    super::check(state, job)?.passed()?;
    let trainer = trainer::find(&job.trainer)?;
    let installation = state
        .training_computer
        .installation(state, trainer)
        .ok_or_else(|| message("training_not_installed"))?;
    if !Folder::of(&state.db.root, &job.id).request().is_file() {
        let (db, job) = (state.db.clone(), job.clone());
        let (installation, stop) = (installation.clone(), stop.clone());
        blocking(move || snapshot::write(&db, &job, trainer, &installation, &stop)).await?;
    } else {
        snapshot::rebase(&Folder::of(&state.db.root, &job.id), &installation.base)?;
    }
    Ok(installation)
}

/// Open the log of all trainers. The running one holds a lock on it until it ends, even if the app
/// has ended before, so two of them never write into the same folder.
async fn open_log(root: &Path, stop: &CancellationToken) -> Result<File> {
    let logs = root.join("logs");
    std::fs::create_dir_all(&logs)?;
    let log = File::options()
        .append(true)
        .create(true)
        .open(logs.join("training.log"))?;
    #[cfg(unix)]
    while fs2::FileExt::try_lock_exclusive(&log).is_err() {
        tokio::select! {
            () = stop.cancelled() => break,
            () = tokio::time::sleep(Duration::from_millis(500)) => {}
        }
    }
    if stop.is_cancelled() {
        return Err(Error::Cancelled);
    }
    Ok(log)
}

/// Whether both files of the adapter exist and are kept with the job.
fn is_complete(adapter: &Adapter, folder: &Folder) -> bool {
    let Ok(output) = folder.output().canonicalize() else {
        return false;
    };
    [&adapter.weights, &adapter.config].iter().all(|file| {
        file.canonicalize()
            .is_ok_and(|file| file.is_file() && file.starts_with(&output))
    })
}

fn ending(state: &AppState, id: &str, outcome: Result<Outcome>) -> Ending {
    let (status, error, error_clip, peak_memory_bytes) = match outcome {
        Ok(Outcome::Trained(adapter)) => (Status::Done, None, None, adapter.peak_memory_bytes),
        Ok(Outcome::Stopped) | Err(Error::Cancelled) => (Status::Stopped, None, None, None),
        Ok(Outcome::Failed(failure)) => {
            let clip = affected_clip(state, id, &failure);
            (Status::Failed, Some(text(&failure.code)), clip, None)
        }
        Err(error) => (Status::Failed, Some(error.to_string()), None, None),
    };
    Ending {
        status,
        error,
        error_clip,
        seconds: 0.0,
        peak_memory_bytes,
    }
}

fn affected_clip(state: &AppState, id: &str, failure: &Failure) -> Option<String> {
    let request = Folder::of(&state.db.root, id).request();
    let clip = snapshot::clip(&request, failure.item?)?;
    state.db.training_clip_name(&clip).ok()?
}

/// The text of the interface for a code. A trainer may be newer than the app.
fn text(code: &str) -> String {
    let known = CODES.contains(&code);
    format!(
        "training_error_{}",
        if known { code } else { "training_failed" }
    )
}
