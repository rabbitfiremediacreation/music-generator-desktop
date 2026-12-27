//! A band that keeps the phase of everything in it.
use crate::mastering::delay::Pair;
use std::f64::consts::{FRAC_PI_2, PI};

/// Seconds that the filter looks ahead, long enough for the fades of the exciter.
const REACH_SECONDS: f64 = 0.00265;
/// Frequencies at which the filter follows its fades.
const POINTS: usize = 512;

/// Where a fade begins and ends, in hertz.
pub(super) type Fade = (f64, f64);

pub(super) struct BandPass {
    taps: Vec<f64>,
    history: Vec<Pair>,
    position: usize,
}

impl BandPass {
    /// Lets pass what lies between the first and the second fade.
    pub fn new((low, high): (Fade, Fade), rate: f64) -> Self {
        let reach = (REACH_SECONDS * rate) as usize;
        let passed: Vec<_> = (0..POINTS)
            .map(|point| {
                let share = (point as f64 + 0.5) / POINTS as f64;
                let hertz = share * rate / 2.0;
                (share, risen(low, hertz) * (1.0 - risen(high, hertz)))
            })
            .collect();
        let taps: Vec<_> = (0..=2 * reach)
            .map(|index| {
                let distance = index as f64 - reach as f64;
                let window = (PI * distance / (2 * reach + 2) as f64).cos().powi(2);
                let sum: f64 = passed
                    .iter()
                    .map(|(share, gain)| gain * (PI * share * distance).cos())
                    .sum();
                window * sum / POINTS as f64
            })
            .collect();
        Self {
            history: vec![[0.0; 2]; 2 * taps.len()],
            taps,
            position: 0,
        }
    }

    pub fn latency(&self) -> usize {
        self.taps.len() / 2
    }

    pub fn process(&mut self, pair: Pair) -> Pair {
        let length = self.taps.len();
        self.history[self.position] = pair;
        self.history[self.position + length] = pair;
        self.position = (self.position + 1) % length;
        let window = &self.history[self.position..][..length];
        window
            .iter()
            .zip(&self.taps)
            .fold([0.0; 2], |sum, (pair, tap)| {
                [sum[0] + pair[0] * tap, sum[1] + pair[1] * tap]
            })
    }
}

/// How far a fade has risen at a frequency, from 0 to 1.
fn risen((from, to): Fade, hertz: f64) -> f64 {
    let share = (hertz / from).log2() / (to / from).log2();
    (share.clamp(0.0, 1.0) * FRAC_PI_2).sin().powi(2)
}
