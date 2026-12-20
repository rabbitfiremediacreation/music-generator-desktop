//! Stereo-linked true-peak limiter that lowers the gain before a peak arrives.
use super::{
    audio::Block,
    chain::Stage,
    true_peak::{self, TruePeak},
};
use std::collections::VecDeque;

const LOOKAHEAD_MS: f64 = 5.0;
const RELEASE_MS: f64 = 120.0;

pub(super) struct Limiter {
    gain: f64,
    ceiling: f64,
    peaks: TruePeak,
    delay: VecDeque<[f64; 2]>,
    minimum: SlidingMinimum,
    release: f64,
    envelope: f64,
    ramp: VecDeque<f64>,
    ramp_sum: f64,
}

impl Limiter {
    /// Apply `gain` and keep the result below `ceiling`, both as amplitudes.
    pub fn new(gain: f64, ceiling: f64, rate: f64) -> Self {
        let lookahead = (rate * LOOKAHEAD_MS / 1000.0).round() as usize;
        Self {
            gain,
            ceiling,
            peaks: TruePeak::new(),
            delay: VecDeque::from(vec![[0.0; 2]; lookahead + true_peak::DELAY]),
            minimum: SlidingMinimum::new(lookahead + 2),
            release: 1.0 - (-1000.0 / (RELEASE_MS * rate)).exp(),
            envelope: 1.0,
            ramp: VecDeque::from(vec![1.0; lookahead]),
            ramp_sum: lookahead as f64,
        }
    }

    /// Average the held gain over the lookahead so that it reaches its minimum together with the peak.
    fn next_gain(&mut self, peak: f64) -> f64 {
        let wanted = if peak > self.ceiling {
            self.ceiling / peak
        } else {
            1.0
        };
        let held = self.minimum.add(wanted);
        self.envelope = held.min(self.envelope + (1.0 - self.envelope) * self.release);
        self.ramp_sum += self.envelope;
        self.ramp.push_back(self.envelope);
        self.ramp_sum -= self.ramp.pop_front().unwrap_or(1.0);
        self.ramp_sum / self.ramp.len() as f64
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
            let gain = self.next_gain(peak);
            self.delay.push_back(input);
            let delayed = self.delay.pop_front().unwrap_or_default();
            *pair = delayed.map(|sample| sample * gain);
        }
    }
}

/// Smallest of the last `width` values in constant time per value.
struct SlidingMinimum {
    width: u64,
    index: u64,
    candidates: VecDeque<(u64, f64)>,
}

impl SlidingMinimum {
    fn new(width: usize) -> Self {
        Self {
            width: width as u64,
            index: 0,
            candidates: VecDeque::new(),
        }
    }

    fn add(&mut self, value: f64) -> f64 {
        while self
            .candidates
            .back()
            .is_some_and(|(_, last)| *last >= value)
        {
            self.candidates.pop_back();
        }
        self.candidates.push_back((self.index, value));
        self.index += 1;
        while self
            .candidates
            .front()
            .is_some_and(|(index, _)| index + self.width < self.index)
        {
            self.candidates.pop_front();
        }
        self.candidates
            .front()
            .map_or(value, |(_, minimum)| *minimum)
    }
}
