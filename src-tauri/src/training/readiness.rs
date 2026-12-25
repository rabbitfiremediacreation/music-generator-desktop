//! The only place that decides whether a dataset can be trained.
use super::dataset::{Recording, Split, UsageRight};
use serde::Serialize;

/// The length both trainers accept, in seconds.
const SHORTEST: f64 = 1.0;
const LONGEST: f64 = 600.0;
/// Seconds lost when a length is written as a decimal number.
const ROUNDING: f64 = 1e-6;

/// Something the user still has to do, shown where it belongs.
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Issue {
    NoTrainingClip,
    UsageRight,
    Caption,
    TooShort,
    TooLong,
}

pub(super) fn dataset(recordings: &[Recording]) -> Vec<Issue> {
    let trains = |item: &Recording| item.split == Split::Train && !item.clips.is_empty();
    found([(Issue::NoTrainingClip, !recordings.iter().any(trains))])
}

pub(super) fn recording(right: Option<UsageRight>) -> Vec<Issue> {
    found([(Issue::UsageRight, right.is_none())])
}

/// An end before the start counts as too short.
pub(super) fn clip(start: f64, end: f64, caption: &str) -> Vec<Issue> {
    let length = end - start;
    found([
        (Issue::Caption, caption.trim().is_empty()),
        (Issue::TooShort, length < SHORTEST - ROUNDING),
        (Issue::TooLong, length > LONGEST + ROUNDING),
    ])
}

fn found<const N: usize>(checks: [(Issue, bool); N]) -> Vec<Issue> {
    checks
        .into_iter()
        .filter_map(|(issue, applies)| applies.then_some(issue))
        .collect()
}
