//! Stores what a trainer reports and passes it on to the interface.
use super::{curve::Curve, process, Folder, Phase};
use crate::{
    db::Database,
    engine::progress::Progress,
    error::Result,
    runtime::{JobProgress, Operation},
};
use std::time::{Duration, Instant};

/// A trainer can report many steps per second. The interface and the database need fewer.
const INTERVAL: Duration = Duration::from_secs(1);
/// So many steps have to be measured before they say something about the rest.
const MEASURED_STEPS: u32 = 5;

pub(super) struct Recorder<'a, Notify> {
    db: &'a Database,
    job: &'a str,
    operation: &'a Operation,
    notify: Notify,
    started: Instant,
    shown: Option<(Phase, Instant)>,
    curve: Curve,
    /// When the training phase of this run began, and with which step.
    pace: Option<(Instant, u32)>,
}

impl<'a, Notify: Fn(Option<JobProgress>)> Recorder<'a, Notify> {
    pub(super) fn new(
        db: &'a Database,
        job: &'a str,
        steps: u32,
        operation: &'a Operation,
        notify: Notify,
    ) -> Self {
        Self {
            db,
            job,
            operation,
            notify,
            started: Instant::now(),
            shown: None,
            curve: Curve::new(steps),
            pace: None,
        }
    }

    /// Store and show a progress, unless another one of the same phase was shown just now.
    pub(super) fn show(&mut self, phase: Phase, completed: u32, total: u32) -> Result<()> {
        let recent = self
            .shown
            .is_some_and(|(shown, at)| shown == phase && at.elapsed() < INTERVAL);
        if recent && completed < total {
            return Ok(());
        }
        self.shown = Some((phase, Instant::now()));
        self.db
            .note_training_progress(self.job, phase, completed, total)?;
        let progress = Progress {
            step: (total > 0).then_some(completed),
            total_steps: (total > 0).then_some(total),
            elapsed_seconds: self.started.elapsed().as_secs(),
            ..Progress::new(name(phase))
        };
        let remaining = self.remaining(phase, completed, total);
        let update =
            self.operation
                .report_measured(progress, percent(phase, completed, total), remaining);
        (self.notify)(update);
        Ok(())
    }

    fn progress(&mut self, progress: &process::Progress) -> Result<()> {
        let (phase, completed) = (progress.phase, progress.completed);
        if phase == Phase::Train {
            self.pace.get_or_insert((Instant::now(), completed));
        }
        let point = progress
            .loss
            .filter(|loss| phase == Phase::Train && loss.is_finite())
            .and_then(|loss| self.curve.add(completed, loss));
        if let Some((step, loss)) = point {
            self.db.add_training_loss(self.job, step, loss)?;
        }
        self.show(phase, completed, progress.total)
    }

    /// Only a checkpoint in the folder of the job counts, because only that is kept with it.
    fn checkpoint(&mut self, checkpoint: &process::Checkpoint) -> Result<()> {
        let root = Folder::of(&self.db.root, self.job).checkpoints();
        let (root, folder) = (root.canonicalize()?, checkpoint.folder.canonicalize()?);
        if let Some(folder) = folder
            .strip_prefix(root)
            .ok()
            .and_then(|path| path.to_str())
        {
            self.db
                .add_training_checkpoint(self.job, checkpoint.step, folder)?;
            (self.notify)(None);
        }
        Ok(())
    }

    /// Only the steps of this run tell how fast it is.
    fn remaining(&self, phase: Phase, completed: u32, total: u32) -> Option<u64> {
        let (since, first) = self.pace.filter(|_| phase == Phase::Train)?;
        let steps = completed.saturating_sub(first);
        if steps < MEASURED_STEPS {
            return None;
        }
        let per_step = since.elapsed().as_secs_f64() / f64::from(steps);
        Some((per_step * f64::from(total.saturating_sub(completed))).ceil() as u64)
    }
}

/// A line that cannot be stored must not end hours of training.
impl<Notify: Fn(Option<JobProgress>)> process::Listener for Recorder<'_, Notify> {
    fn progress(&mut self, progress: process::Progress) {
        if let Err(error) = Recorder::progress(self, &progress) {
            tracing::warn!(%error, "Could not record the progress of a training");
        }
    }

    fn checkpoint(&mut self, checkpoint: process::Checkpoint) {
        if let Err(error) = Recorder::checkpoint(self, &checkpoint) {
            tracing::warn!(%error, "Could not record a checkpoint of a training");
        }
    }

    fn held_out(&mut self, process::HeldOut { step, loss }: process::HeldOut) {
        match self.db.add_training_held_out(self.job, step, loss) {
            Ok(()) => (self.notify)(None),
            Err(error) => tracing::warn!(%error, "Could not record a measurement of a training"),
        }
    }
}

/// The name of a phase among the phases of all jobs.
fn name(phase: Phase) -> &'static str {
    match phase {
        Phase::Prepare => "training_prepare",
        Phase::Cache => "training_cache",
        Phase::Train => "training_train",
    }
}

/// The share of the whole job. The first two phases are short compared with the training.
fn percent(phase: Phase, completed: u32, total: u32) -> u8 {
    let (start, end) = match phase {
        Phase::Prepare => (0.0, 2.0),
        Phase::Cache => (2.0, 10.0),
        Phase::Train => (10.0, 100.0),
    };
    let share = f64::from(completed.min(total)) / f64::from(total.max(1));
    (start + (end - start) * share) as u8
}
