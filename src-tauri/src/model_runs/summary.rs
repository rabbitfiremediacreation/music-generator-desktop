use super::{ModelRun, Outcome};
use crate::catalog::Selection;
use serde::Serialize;

/// The requested length of a song; `None` when the model chose it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Length {
    pub duration_seconds: Option<f64>,
}

impl Length {
    /// Pick one known length, or report an unknown one when there is nothing better.
    fn pick(lengths: &[Option<f64>], prefer: fn(f64, f64) -> f64) -> Option<Self> {
        (!lengths.is_empty()).then(|| Self {
            duration_seconds: lengths.iter().copied().flatten().reduce(prefer),
        })
    }
}

/// What this computer has shown about one model.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RunSummary {
    pub selection: Selection,
    /// The longest song that finished.
    pub completed: Option<Length>,
    /// The shortest song that ran out of memory and has not finished since.
    pub out_of_memory: Option<Length>,
}

impl RunSummary {
    fn new(selection: &Selection, runs: &[ModelRun]) -> Self {
        let mut completed = Vec::new();
        let mut open_failures = Vec::new();
        for run in runs.iter().filter(|run| run.selection == *selection) {
            match run.outcome {
                Outcome::Completed => {
                    completed.push(run.duration_seconds);
                    open_failures.retain(|&failed| !disproves(run.duration_seconds, failed));
                }
                Outcome::OutOfMemory => open_failures.push(run.duration_seconds),
                _ => {}
            }
        }
        Self {
            selection: selection.clone(),
            completed: Length::pick(&completed, f64::max),
            out_of_memory: Length::pick(&open_failures, f64::min),
        }
    }
}

/// A success outdates failures up to its own length. Known and unknown lengths are not comparable.
fn disproves(completed: Option<f64>, failed: Option<f64>) -> bool {
    match (completed, failed) {
        (Some(completed), Some(failed)) => completed >= failed,
        (None, None) => true,
        _ => false,
    }
}

/// Expects the oldest run first, so only later successes outdate a memory failure.
pub(super) fn summarize(runs: &[ModelRun]) -> Vec<RunSummary> {
    let mut selections: Vec<&Selection> = Vec::new();
    for run in runs {
        if !selections.contains(&&run.selection) {
            selections.push(&run.selection);
        }
    }
    selections
        .into_iter()
        .map(|selection| RunSummary::new(selection, runs))
        .collect()
}
