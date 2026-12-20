//! Stereo-linked true-peak limiter that lowers the gain before a peak arrives.
use super::{
    audio::Block,
    chain::Stage,
    gain::{lookahead, GainCurve, Release},
    true_peak::{self, TruePeak},
};
use std::collections::VecDeque;

pub(super) struct Limiter {
    gain: f64,
    ceiling: f64,
    peaks: TruePeak,
    delay: VecDeque<[f64; 2]>,
    curve: GainCurve,
}

impl Limiter {
    /// Apply `gain` and keep the result below `ceiling`, both as amplitudes.
    pub fn new(gain: f64, ceiling: f64, release: Release, rate: f64) -> Self {
        Self {
            gain,
            ceiling,
            peaks: TruePeak::new(),
            delay: VecDeque::from(vec![[0.0; 2]; lookahead(rate) + true_peak::DELAY]),
            curve: GainCurve::new(release, rate),
        }
    }
}

impl Stage for Limiter {
    fn latency(&self) -> usize {
        self.delay.len()
    }

    fn process(&mut self, block: &mut Block) {
        for pair in block {
            let input = pair.map(|sample| sample * self.gain);
            let peak = self.peaks.add(input);
            let gain = self.curve.next(self.ceiling / peak.max(self.ceiling));
            self.delay.push_back(input);
            let delayed = self.delay.pop_front().unwrap_or_default();
            *pair = delayed.map(|sample| sample * gain);
        }
    }
}
