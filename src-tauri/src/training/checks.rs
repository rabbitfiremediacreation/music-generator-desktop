//! Everything that is checked before a training is accepted, and once more before it runs.
use super::{
    dataset::{Clip, Dataset, Split},
    options::Options,
    origin::ensure_allowed,
    trainer::Trainer,
};
use crate::{
    error::{message, Result},
    state::AppState,
};
use serde::Serialize;

/// Two channels of 32 bit samples.
const BYTES_PER_FRAME: f64 = 8.0;
/// Kept free for the cache of the trainer and the rest of the computer.
const RESERVE: u64 = 1 << 30;

/// The names are texts of the interface. Any problem prevents the training, a warning does not.
#[derive(Debug, Serialize)]
pub struct Check {
    pub problems: Vec<&'static str>,
    pub warnings: Vec<&'static str>,
    pub required_bytes: u64,
    pub free_bytes: u64,
}

impl Check {
    /// Report the first problem as an error.
    pub(super) fn passed(&self) -> Result<()> {
        self.problems
            .first()
            .map_or(Ok(()), |problem| Err(message(*problem)))
    }
}

/// Check a training that still has to take its clips from the dataset.
pub(super) fn new_training(
    state: &AppState,
    trainer: &Trainer,
    options: &Options,
    dataset: &Dataset,
) -> Result<Check> {
    let mut check = started_training(state, trainer, options, 0)?;
    let seconds = || training_clips(dataset).map(|clip| (clip.end - clip.start).max(0.0));
    check.required_bytes +=
        (seconds().sum::<f64>() * f64::from(trainer.rate) * BYTES_PER_FRAME) as u64;
    check.note_space();
    if !dataset.ready {
        check.problems.insert(0, "training_not_ready");
    }
    if ensure_allowed(dataset, trainer.provider).is_err() {
        check.problems.insert(0, "training_origin");
    }
    let scarce = trainer.recommended.as_ref().is_some_and(|recommended| {
        state.training_computer.memory() < recommended.memory
            && seconds().any(|length| length > recommended.seconds)
    });
    if scarce {
        check.warnings.push("training_memory_warning");
    }
    Ok(check)
}

/// Check a training that has its own copy of the clips and `completed` steps behind it.
pub(super) fn started_training(
    state: &AppState,
    trainer: &Trainer,
    options: &Options,
    completed: u32,
) -> Result<Check> {
    let computer = &state.training_computer;
    let checkpoint = trainer.checkpoint_bytes_per_rank * u64::from(options.rank);
    let mut check = Check {
        problems: Vec::new(),
        warnings: Vec::new(),
        required_bytes: checkpoint * u64::from(options.checkpoints_after(completed)) + RESERVE,
        free_bytes: computer.free_space(&state.db.root)?,
    };
    if computer.installation(trainer).is_none() {
        check.problems.push("training_not_installed");
    }
    if !options.valid() {
        check.problems.push("training_options");
    }
    let minimum = trainer.minimum_memory.unwrap_or(0);
    if computer.memory() < minimum {
        check.problems.push("training_memory");
    }
    check.note_space();
    Ok(check)
}

impl Check {
    fn note_space(&mut self) {
        const PROBLEM: &str = "training_disk_space";
        if self.free_bytes < self.required_bytes && !self.problems.contains(&PROBLEM) {
            self.problems.push(PROBLEM);
        }
    }
}

pub(super) fn training_clips(dataset: &Dataset) -> impl Iterator<Item = &Clip> {
    let recordings = dataset.recordings.iter();
    recordings
        .filter(|recording| recording.split == Split::Train)
        .flat_map(|recording| &recording.clips)
}
