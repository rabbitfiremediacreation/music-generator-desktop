//! Gain that falls before a peak arrives and recovers after it.
use std::collections::VecDeque;

const LOOKAHEAD_MS: f64 = 5.0;

/// How many frames the gain needs to reach a peak in time.
pub(super) fn lookahead(rate: f64) -> usize {
    (rate * LOOKAHEAD_MS / 1000.0).round() as usize
}

/// How the gain returns to one.
pub(super) enum Release {
    Steady(f64),
    /// Fast after a single peak, slow while one peak follows the other.
    Adaptive {
        fast: f64,
        fall: f64,
        rise: f64,
        sustained: f64,
    },
}

impl Release {
    pub fn steady(ms: f64, rate: f64) -> Self {
        Self::Steady(step(ms, rate))
    }

    pub fn adaptive(rate: f64) -> Self {
        Self::Adaptive {
            fast: step(25.0, rate),
            fall: step(150.0, rate),
            rise: step(300.0, rate),
            sustained: 1.0,
        }
    }

    fn recover(&mut self, held: f64, envelope: f64) -> f64 {
        match self {
            Self::Steady(step) => held.min(envelope + (1.0 - envelope) * *step),
            Self::Adaptive {
                fast,
                fall,
                rise,
                sustained,
            } => {
                let step = if held < *sustained { fall } else { rise };
                *sustained += (held - *sustained) * *step;
                held.min(envelope + (1.0 - envelope) * *fast)
                    .min(*sustained)
            }
        }
    }
}

/// Share of the distance that a one-pole filter covers per frame.
fn step(ms: f64, rate: f64) -> f64 {
    1.0 - (-1000.0 / (ms * rate)).exp()
}

/// Averages the held gain over the lookahead so that it reaches its minimum together with the peak.
pub(super) struct GainCurve {
    minimum: SlidingMinimum,
    release: Release,
    envelope: f64,
    ramp: VecDeque<f64>,
    ramp_sum: f64,
}

impl GainCurve {
    pub fn new(release: Release, rate: f64) -> Self {
        let lookahead = lookahead(rate);
        Self {
            minimum: SlidingMinimum::new(lookahead + 2),
            release,
            envelope: 1.0,
            ramp: VecDeque::from(vec![1.0; lookahead]),
            ramp_sum: lookahead as f64,
        }
    }

    /// Add the gain wanted now and return the gain for the frame `lookahead` frames ago.
    pub fn next(&mut self, wanted: f64) -> f64 {
        let held = self.minimum.add(wanted);
        self.envelope = self.release.recover(held, self.envelope);
        self.ramp_sum += self.envelope;
        self.ramp.push_back(self.envelope);
        self.ramp_sum -= self.ramp.pop_front().unwrap_or(1.0);
        self.ramp_sum / self.ramp.len() as f64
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
