//! Lowers only the range that causes a peak, so a kick leaves voices and cymbals alone.
use super::super::{
    audio::Block,
    chain::Stage,
    gain::{lookahead, GainCurve, Release},
};
use std::collections::VecDeque;

const CROSSOVERS_HZ: [f64; 2] = [150.0, 3_500.0];
/// Low notes need a slower release than cymbals.
const RELEASES_MS: [f64; 3] = [150.0, 80.0, 40.0];
const LEAST_GAIN: f64 = 0.1;

type Pair = [f64; 2];

pub(super) struct Bands {
    gain: f64,
    ceiling: f64,
    low: Split,
    high: Split,
    low_delay: Delay,
    bands: [(GainCurve, Delay); 3],
    latency: usize,
}

impl Bands {
    /// Apply `gain` and bring peaks down to `ceiling`, both as amplitudes.
    pub fn new(gain: f64, ceiling: f64, rate: f64) -> Self {
        let [low, high] = CROSSOVERS_HZ.map(|frequency| Split::new(frequency, rate));
        let ahead = lookahead(rate);
        Self {
            gain,
            ceiling,
            low_delay: Delay::new(high.latency()),
            latency: low.latency() + high.latency() + ahead,
            low,
            high,
            bands: RELEASES_MS.map(|ms| {
                let curve = GainCurve::new(Release::steady(ms, rate), rate);
                (curve, Delay::new(ahead))
            }),
        }
    }
}

impl Stage for Bands {
    fn latency(&self) -> usize {
        self.latency
    }

    fn process(&mut self, block: &mut Block) {
        for pair in block {
            let (low, rest) = self.low.process(pair.map(|sample| sample * self.gain));
            let (mid, high) = self.high.process(rest);
            let parts = [self.low_delay.process(low), mid, high];
            let [left, right] =
                [0, 1].map(|side| shares(parts.map(|part| part[side]), self.ceiling));
            *pair = [0.0; 2];
            for (index, (curve, delay)) in self.bands.iter_mut().enumerate() {
                let gain = curve.next(left[index].min(right[index]));
                let part = delay.process(parts[index]);
                *pair = [pair[0] + part[0] * gain, pair[1] + part[1] * gain];
            }
        }
    }
}

/// Gains that bring the sum of the parts down to the ceiling. Each part pays for its share of the
/// peak, so the greatest one is lowered most.
pub(super) fn shares(parts: [f64; 3], ceiling: f64) -> [f64; 3] {
    let sum: f64 = parts.iter().sum();
    let excess = sum.abs() - ceiling;
    if excess <= 0.0 {
        return [1.0; 3];
    }
    let causes = parts.map(|part| (part * sum.signum()).max(0.0));
    let power: f64 = causes.iter().map(|cause| cause * cause).sum();
    causes.map(|cause| (1.0 - excess * cause / power).max(LEAST_GAIN))
}

/// Divides a signal at a frequency. Both halves add up to exactly the delayed signal.
struct Split {
    averages: [Average; 4],
    delay: Delay,
}

impl Split {
    fn new(frequency: f64, rate: f64) -> Self {
        // Four averages in a row lose half their power at this share of the rate over their length.
        let half = (0.2215 * rate / frequency / 2.0) as usize;
        Self {
            averages: std::array::from_fn(|_| Average::new(2 * half + 1)),
            delay: Delay::new(4 * half),
        }
    }

    fn latency(&self) -> usize {
        self.delay.0.len()
    }

    fn process(&mut self, pair: Pair) -> (Pair, Pair) {
        let low = self
            .averages
            .iter_mut()
            .fold(pair, |pair, average| average.process(pair));
        let whole = self.delay.process(pair);
        (low, [whole[0] - low[0], whole[1] - low[1]])
    }
}

/// Mean of the last frames.
struct Average {
    frames: VecDeque<Pair>,
    sum: Pair,
}

impl Average {
    fn new(length: usize) -> Self {
        Self {
            frames: VecDeque::from(vec![[0.0; 2]; length]),
            sum: [0.0; 2],
        }
    }

    fn process(&mut self, pair: Pair) -> Pair {
        self.frames.push_back(pair);
        let oldest = self.frames.pop_front().unwrap_or_default();
        self.sum = [0, 1].map(|side| self.sum[side] + pair[side] - oldest[side]);
        self.sum.map(|sum| sum / self.frames.len() as f64)
    }
}

struct Delay(VecDeque<Pair>);

impl Delay {
    fn new(frames: usize) -> Self {
        Self(VecDeque::from(vec![[0.0; 2]; frames]))
    }

    fn process(&mut self, pair: Pair) -> Pair {
        self.0.push_back(pair);
        self.0.pop_front().unwrap_or_default()
    }
}
