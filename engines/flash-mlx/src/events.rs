//! Progress for the calling app: one JSON object per line on standard output.
//!
//! The caller keeps this output in a log, so it never contains lyrics, plans or scores.

use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    Plan,
    Score,
    Music,
    Render,
    Decode,
}

impl Step {
    pub fn name(self) -> &'static str {
        match self {
            Self::Plan => "plan",
            Self::Score => "score",
            Self::Music => "music",
            Self::Render => "render",
            Self::Decode => "decode",
        }
    }
}

#[derive(Serialize)]
pub struct Progress {
    step: Step,
    done: usize,
    total: usize,
}

impl Progress {
    pub fn new(step: Step, done: usize, total: usize) -> Self {
        Self { step, done, total }
    }

    pub fn print(&self) {
        println!(
            "{}",
            serde_json::to_string(self).expect("progress is plain data")
        );
    }
}
