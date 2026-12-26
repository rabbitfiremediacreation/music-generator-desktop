//! Seconds spent in each phase of this process.

use crate::events::Phase;
use std::{collections::BTreeMap, time::Instant};

pub struct Stopwatch {
    last: Instant,
    pub seconds: BTreeMap<Phase, f64>,
}

impl Default for Stopwatch {
    /// A running stopwatch.
    fn default() -> Self {
        Self {
            last: Instant::now(),
            seconds: BTreeMap::new(),
        }
    }
}

impl Stopwatch {
    /// Everything since the last lap belongs to `phase`.
    pub fn lap(&mut self, phase: Phase) {
        let seconds = self.last.elapsed().as_secs_f64();
        self.last = Instant::now();
        self.seconds
            .insert(phase, (seconds * 1000.0).round() / 1000.0);
    }
}
