//! Peaks between the samples, estimated with eightfold oversampling.
use std::f64::consts::PI;

const PHASES: usize = 8;
const TAPS: usize = 64;
pub(super) const DELAY: usize = TAPS / 2;

/// Interpolates the points after every frame. The long filter also follows peaks that build up over
/// several alternating samples. All points of a frame are summed up side by side, which lets the
/// processor calculate them at once.
pub(super) struct TruePeak {
    taps: [[f32; PHASES]; TAPS],
    history: [[f32; 2]; 2 * TAPS],
    position: usize,
}

impl TruePeak {
    pub fn new() -> Self {
        let phases: [[f64; TAPS]; PHASES] =
            std::array::from_fn(|phase| interpolator(phase as f64 / PHASES as f64));
        Self {
            taps: std::array::from_fn(|tap| phases.map(|phase| phase[tap] as f32)),
            history: [[0.0; 2]; 2 * TAPS],
            position: 0,
        }
    }

    /// The greater channel peak between the frame `DELAY` frames ago and its successor.
    pub fn add(&mut self, pair: [f64; 2]) -> f64 {
        let pair = pair.map(|sample| sample as f32);
        self.history[self.position] = pair;
        self.history[self.position + TAPS] = pair;
        self.position = (self.position + 1) % TAPS;
        let window = &self.history[self.position..][..TAPS];
        let (mut left, mut right) = ([0.0_f32; PHASES], [0.0_f32; PHASES]);
        for (pair, taps) in window.iter().zip(&self.taps) {
            for phase in 0..PHASES {
                left[phase] += pair[0] * taps[phase];
                right[phase] += pair[1] * taps[phase];
            }
        }
        let peak = left
            .iter()
            .chain(&right)
            .fold(0.0_f32, |peak, value| peak.max(value.abs()));
        f64::from(peak)
    }
}

/// Hann-windowed sinc that reads the signal at a fraction behind the middle of the window.
fn interpolator(fraction: f64) -> [f64; TAPS] {
    let mut taps = std::array::from_fn(|index| {
        let distance = index as f64 - (TAPS - 1 - DELAY) as f64 - fraction;
        if distance == 0.0 {
            return 1.0;
        }
        let window = (PI * distance / TAPS as f64).cos().powi(2);
        (PI * distance).sin() / (PI * distance) * window
    });
    let sum: f64 = taps.iter().sum();
    taps.iter_mut().for_each(|tap| *tap /= sum);
    taps
}
