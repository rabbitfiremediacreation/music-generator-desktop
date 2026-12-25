//! What a training tells the app: one JSON object per line on standard output.

use anyhow::Error;
use serde::Serialize;
use std::{
    collections::BTreeMap,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Prepare,
    Cache,
    Train,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event<'a> {
    Progress {
        phase: Phase,
        completed: usize,
        total: usize,
        #[serde(skip_serializing_if = "Option::is_none")]
        loss: Option<f32>,
    },
    /// `folder` holds a usable adapter.
    Checkpoint { step: u32, folder: &'a Path },
    /// The loss of the recordings that are not trained, after `step` steps. Step 0 is the model
    /// without the adapter.
    HeldOut { step: u32, loss: f32 },
    Probe {
        base: &'a str,
        device: &'a str,
        versions: BTreeMap<&'a str, String>,
    },
    Result {
        weights: PathBuf,
        config: PathBuf,
        peak_memory_bytes: u64,
        seconds: &'a BTreeMap<Phase, f64>,
    },
    Error {
        code: Code,
        #[serde(skip_serializing_if = "Option::is_none")]
        item: Option<usize>,
    },
}

impl Event<'_> {
    /// Tell that a phase got to `completed`.
    pub fn progress(phase: Phase, completed: usize, total: usize, loss: Option<f32>) {
        let event = Event::Progress {
            phase,
            completed,
            total,
            loss,
        };
        event.print();
    }

    pub fn print(&self) {
        let line = serde_json::to_string(self).expect("events are plain data");
        // If the app is gone, nobody hears it, but the last step still has to be saved.
        let _ = writeln!(std::io::stdout(), "{line}");
    }
}

/// Failures the app can explain.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Code {
    InvalidRequest,
    BaseMissing,
    BaseMismatch,
    AudioUnreadable,
    AudioTooLong,
    CheckpointMismatch,
    AcceleratorMissing,
    OutOfMemory,
    TrainingDiverged,
    TrainingFailed,
}

/// Marks an error with its code and, if it lies there, the index of a recording.
#[derive(Clone, Copy, Debug)]
pub struct Failure {
    pub code: Code,
    pub item: Option<usize>,
}

impl Failure {
    pub fn in_recording(code: Code, item: usize) -> Self {
        Self {
            code,
            item: Some(item),
        }
    }
}

impl From<Code> for Failure {
    fn from(code: Code) -> Self {
        Self { code, item: None }
    }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(formatter, "{:?}", self.code)?;
        self.item
            .map_or(Ok(()), |item| write!(formatter, " in recording {item}"))
    }
}

impl std::error::Error for Failure {}

/// The words MLX uses when memory runs out.
const MEMORY_FAILURES: [&str; 4] = [
    "out of memory",
    "insufficient memory",
    "attempting to allocate",
    "unable to allocate",
];

/// Only the code goes to the app. The text can contain private paths and belongs to the log.
pub fn report(error: &Error) {
    let text = format!("{error:#}").to_lowercase();
    let exhausted = MEMORY_FAILURES.iter().any(|phrase| text.contains(phrase));
    let known = error.downcast_ref::<Failure>().copied();
    let Failure { code, item } = known.unwrap_or_else(|| match exhausted {
        true => Code::OutOfMemory.into(),
        false => Code::TrainingFailed.into(),
    });
    Event::Error { code, item }.print();
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::Context;

    #[test]
    fn events_have_the_form_every_trainer_uses() {
        let line = |event: Event| serde_json::to_string(&event).unwrap();
        let progress = |loss| Event::Progress {
            phase: Phase::Train,
            completed: 1,
            total: 9,
            loss,
        };
        assert_eq!(
            line(progress(None)),
            r#"{"type":"progress","phase":"train","completed":1,"total":9}"#
        );
        assert!(line(progress(Some(0.5))).ends_with(r#""loss":0.5}"#));
        let held_out = Event::HeldOut { step: 0, loss: 0.5 };
        assert_eq!(line(held_out), r#"{"type":"held_out","step":0,"loss":0.5}"#);
        let Failure { code, item } = Failure::in_recording(Code::AudioTooLong, 2);
        let failure = Event::Error { code, item };
        assert_eq!(
            line(failure),
            r#"{"type":"error","code":"audio_too_long","item":2}"#
        );
    }

    #[test]
    fn a_failure_is_found_behind_its_cause() {
        let error = Err::<(), _>(anyhow::anyhow!("no such file"))
            .context(Failure::from(Code::BaseMissing))
            .unwrap_err();
        assert_eq!(
            error.downcast_ref::<Failure>().unwrap().code,
            Code::BaseMissing
        );
    }
}
