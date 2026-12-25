//! What the app hears: one JSON object per line on standard output.
use crate::failure::Failure;
use serde::Serialize;
use std::{collections::BTreeMap, path::Path};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Prepare,
    Cache,
    Train,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event<'a> {
    Probe {
        base: &'static str,
        device: &'static str,
        versions: BTreeMap<&'static str, String>,
    },
    Progress {
        phase: Phase,
        completed: u32,
        total: u32,
        #[serde(skip_serializing_if = "Option::is_none")]
        loss: Option<f64>,
    },
    Checkpoint {
        step: u32,
        folder: &'a Path,
    },
    Result {
        weights: &'a Path,
        config: &'a Path,
        #[serde(skip_serializing_if = "Option::is_none")]
        peak_memory_bytes: Option<u64>,
        seconds: &'a BTreeMap<Phase, f64>,
    },
    Error(Failure),
}

/// Print an event. A closed standard output means that the app is gone, which `Stop` notices.
pub fn report(event: &Event) {
    use std::io::Write;
    let mut line = serde_json::to_vec(event).expect("events are plain data");
    line.push(b'\n');
    let _ = std::io::stdout().write_all(&line);
}

pub fn progress(phase: Phase, completed: u32, total: u32) {
    report(&Event::Progress {
        phase,
        completed,
        total,
        loss: None,
    });
}
