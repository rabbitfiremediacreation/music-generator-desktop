//! Points between the samples, and the way back from such points to samples.
use std::f64::consts::PI;

pub(crate) const TAPS: usize = 64;
/// Frames that each direction needs.
pub(crate) const DELAY: usize = TAPS / 2;

type Points<const PHASES: usize> = [[f32; PHASES]; 2];

/// Interpolates the points after every frame. The long filter also follows peaks that build up over
/// several alternating samples. All points of a frame are summed up side by side, which lets the
/// processor calculate them at once.
pub(super) struct Interpolator<const PHASES: usize> {
    taps: [[f32; PHASES]; TAPS],
    history: [[f32; 2]; 2 * TAPS],
    position: usize,
}

impl<const PHASES: usize> Interpolator<PHASES> {
    pub fn new() -> Self {
        let phases: [[f64; TAPS]; PHASES] = std::array::from_fn(|phase| {
            let fraction = phase as f64 / PHASES as f64;
            sinc_taps(|index| index as f64 - (TAPS - 1 - DELAY) as f64 - fraction)
        });
        Self {
            taps: std::array::from_fn(|tap| phases.map(|phase| phase[tap] as f32)),
            history: [[0.0; 2]; 2 * TAPS],
            position: 0,
        }
    }

    /// Both channels between the frame `DELAY` frames ago and its successor.
    pub fn add(&mut self, pair: [f64; 2]) -> Points<PHASES> {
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
        [left, right]
    }
}

/// Removes everything above the range of the samples from interpolated points and returns samples.
pub(super) struct Decimator<const PHASES: usize> {
    taps: [[f32; PHASES]; TAPS],
    history: [Points<PHASES>; 2 * TAPS],
    position: usize,
    silent: usize,
}

impl<const PHASES: usize> Decimator<PHASES> {
    pub fn new() -> Self {
        let phases: [[f64; TAPS]; PHASES] = std::array::from_fn(|phase| {
            let fraction = phase as f64 / PHASES as f64;
            sinc_taps(|index| (TAPS - 1 - DELAY) as f64 - index as f64 - fraction)
        });
        Self {
            taps: std::array::from_fn(|tap| {
                phases.map(|phase| (phase[tap] / PHASES as f64) as f32)
            }),
            history: [[[0.0; PHASES]; 2]; 2 * TAPS],
            position: 0,
            silent: TAPS,
        }
    }

    /// The frame `DELAY` frames before the added points. Silence costs nothing.
    pub fn add(&mut self, points: Points<PHASES>) -> [f64; 2] {
        self.history[self.position] = points;
        self.history[self.position + TAPS] = points;
        self.position = (self.position + 1) % TAPS;
        let sounds = points.iter().flatten().any(|value| *value != 0.0);
        self.silent = if sounds { 0 } else { self.silent + 1 };
        if self.silent >= TAPS {
            return [0.0; 2];
        }
        let window = &self.history[self.position..][..TAPS];
        let mut sum = [0.0_f32; 2];
        for (points, taps) in window.iter().zip(&self.taps) {
            for (sum, channel) in sum.iter_mut().zip(points) {
                *sum += channel.iter().zip(taps).map(|(a, b)| a * b).sum::<f32>();
            }
        }
        sum.map(f64::from)
    }
}

/// Hann-windowed sinc at the given distances from its middle, with a sum of one.
pub(crate) fn sinc_taps(distance: impl Fn(usize) -> f64) -> [f64; TAPS] {
    let mut taps = std::array::from_fn(|index| {
        let distance = distance(index);
        if distance == 0.0 {
            return 1.0;
        }
        if distance.abs() >= DELAY as f64 {
            return 0.0;
        }
        let window = (PI * distance / TAPS as f64).cos().powi(2);
        (PI * distance).sin() / (PI * distance) * window
    });
    let sum: f64 = taps.iter().sum();
    taps.iter_mut().for_each(|tap| *tap /= sum);
    taps
}
