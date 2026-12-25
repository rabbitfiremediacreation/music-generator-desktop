//! Everything that is checked before a training is accepted, and once more before it runs.
use super::{
    dataset::{Clip, Dataset, Split},
    options::Options,
    origin::ensure_allowed,
    trainer::{Installation, Trainer},
};
use crate::{
    catalog::missing_bytes,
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
    /// The size of the weights that are missing in the models folder.
    pub download_bytes: u64,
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
    // Held out clips are copied as well.
    let copied = dataset.recordings.iter().flat_map(|item| &item.clips);
    let copied: f64 = copied.map(length).sum();
    check.required_bytes += (copied * f64::from(trainer.rate) * BYTES_PER_FRAME) as u64;
    check.note_space();
    if !dataset.ready {
        check.problems.insert(0, "training_not_ready");
    }
    if ensure_allowed(dataset, trainer.provider).is_err() {
        check.problems.insert(0, "training_origin");
    }
    let memory = state.training_computer.memory();
    let scarce = trainer.recommended.as_ref().filter(|recommended| {
        memory < recommended.memory
            && training_clips(dataset).any(|clip| length(clip) > recommended.seconds)
    });
    check
        .warnings
        .extend(scarce.map(|recommended| recommended.warning));
    Ok(check)
}

/// In seconds. An unfinished clip can end before it starts.
fn length(clip: &Clip) -> f64 {
    (clip.end - clip.start).max(0.0)
}

/// Check a training that has its own copy of the clips and `completed` steps behind it.
pub(super) fn started_training(
    state: &AppState,
    trainer: &Trainer,
    options: &Options,
    completed: u32,
) -> Result<Check> {
    let computer = &state.training_computer;
    let rank = u64::from(options.rank);
    let checkpoints = u64::from(options.checkpoints_after(completed));
    let space = trainer.checkpoint_bytes_per_rank * checkpoints + trainer.state_bytes_per_rank;
    let mut check = Check {
        problems: Vec::new(),
        warnings: Vec::new(),
        required_bytes: space * rank + RESERVE,
        free_bytes: computer.free_space(&state.db.root)?,
        download_bytes: 0,
    };
    match computer.installation(state, trainer) {
        None => check.problems.push("training_not_installed"),
        Some(Installation { missing, base, .. }) if !missing.is_empty() => {
            check.problems.push("training_weights_missing");
            check.download_bytes = missing_bytes(&base, &missing);
        }
        Some(_) => {}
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
