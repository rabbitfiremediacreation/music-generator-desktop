//! Peaks between the samples, estimated with fourfold oversampling.
use std::f64::consts::PI;

const PHASES: usize = 4;
const TAPS: usize = 16;
pub(super) const DELAY: usize = TAPS / 2;

/// Interpolates three points after every frame.
pub(super) struct TruePeak {
    taps: [[f64; TAPS]; PHASES - 1],
    history: [[f64; 2]; 2 * TAPS],
    position: usize,
}

impl TruePeak {
    pub fn new() -> Self {
        Self {
            taps: std::array::from_fn(|phase| interpolator((phase + 1) as f64 / PHASES as f64)),
            history: [[0.0; 2]; 2 * TAPS],
            position: 0,
        }
    }

    /// The greater channel peak between the frame `DELAY` frames ago and its successor.
    pub fn add(&mut self, pair: [f64; 2]) -> f64 {
        self.history[self.position] = pair;
        self.history[self.position + TAPS] = pair;
        self.position = (self.position + 1) % TAPS;
        let window = &self.history[self.position..][..TAPS];
        let sample = window[TAPS - 1 - DELAY];
        let mut peak = sample[0].abs().max(sample[1].abs());
        for taps in &self.taps {
            let mut sum = [0.0; 2];
            for (pair, tap) in window.iter().zip(taps) {
                sum[0] += pair[0] * tap;
                sum[1] += pair[1] * tap;
            }
            peak = peak.max(sum[0].abs()).max(sum[1].abs());
        }
        peak
    }
}

/// Hann-windowed sinc that reads the signal at a fraction behind the middle of the window.
fn interpolator(fraction: f64) -> [f64; TAPS] {
    let mut taps = std::array::from_fn(|index| {
        let distance = index as f64 - (TAPS - 1 - DELAY) as f64 - fraction;
        let window = (PI * distance / TAPS as f64).cos().powi(2);
        (PI * distance).sin() / (PI * distance) * window
    });
    let sum: f64 = taps.iter().sum();
    taps.iter_mut().for_each(|tap| *tap /= sum);
    taps
}
