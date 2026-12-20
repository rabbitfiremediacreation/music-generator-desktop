//! Peaks between the samples, estimated with eightfold oversampling.
use super::oversample::{self, Interpolator};

const PHASES: usize = 8;
pub(super) const DELAY: usize = oversample::DELAY;

pub(super) struct TruePeak(Interpolator<PHASES>);

impl TruePeak {
    pub fn new() -> Self {
        Self(Interpolator::new())
    }

    /// The greater channel peak between the frame `DELAY` frames ago and its successor.
    pub fn add(&mut self, pair: [f64; 2]) -> f64 {
        let peak = self
            .0
            .add(pair)
            .iter()
            .flatten()
            .fold(0.0_f32, |peak, value| peak.max(value.abs()));
        f64::from(peak)
    }
}
