//! Rounds off short peaks instead of lowering everything around them, so a hit keeps its attack.
use super::super::{
    audio::Block,
    chain::Stage,
    oversample::{Decimator, Interpolator, DELAY},
};
use crate::signal::biquad::amplitude;
use std::collections::VecDeque;

/// Enough oversampling for the harmonics of soft shaping.
const PHASES: usize = 4;
/// The curve starts to bend this far below the ceiling.
const KNEE_DB: f64 = 3.0;
/// Higher peaks are left to the limiter, because shaping them would be heard as distortion.
const MOST_DB: f64 = 4.0;

pub(super) struct Clipper {
    gain: f64,
    curve: Curve,
    points: Interpolator<PHASES>,
    samples: Decimator<PHASES>,
    delay: VecDeque<[f64; 2]>,
}

impl Clipper {
    /// Apply `gain` and round off what rises above `ceiling`, both as amplitudes.
    pub fn new(gain: f64, ceiling: f64) -> Self {
        Self {
            gain,
            curve: Curve::new(ceiling),
            points: Interpolator::new(),
            samples: Decimator::new(),
            delay: VecDeque::from(vec![[0.0; 2]; 2 * DELAY]),
        }
    }
}

impl Stage for Clipper {
    fn latency(&self) -> usize {
        self.delay.len()
    }

    /// Only what the curve removes passes the filters. Everything below the knee stays untouched.
    fn process(&mut self, block: &mut Block) {
        for pair in block {
            let input = pair.map(|sample| sample * self.gain);
            let points = self.points.add(input);
            let removed = self
                .samples
                .add(points.map(|channel| channel.map(|point| self.curve.removed(point))));
            self.delay.push_back(input);
            let delayed = self.delay.pop_front().unwrap_or_default();
            *pair = [delayed[0] - removed[0], delayed[1] - removed[1]];
        }
    }
}

struct Curve {
    knee: f32,
    room: f32,
    least: f32,
}

impl Curve {
    fn new(ceiling: f64) -> Self {
        let knee = ceiling * amplitude(-KNEE_DB);
        Self {
            knee: knee as f32,
            room: (ceiling - knee) as f32,
            least: amplitude(-MOST_DB) as f32,
        }
    }

    /// The part of a point that bends away from it.
    fn removed(&self, point: f32) -> f32 {
        let level = point.abs();
        if level <= self.knee {
            return 0.0;
        }
        let bent = self.knee + self.room * ((level - self.knee) / self.room).tanh();
        (level - bent.max(level * self.least)).copysign(point)
    }
}
