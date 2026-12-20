//! Makes a master louder. Every algorithm treats peaks differently, and the true-peak limiter
//! behind it always keeps the ceiling.
mod bands;
mod clipper;
#[cfg(test)]
mod tests;

use super::{chain::Stage, gain::Release, limiter::Limiter, preset::Target, Maximizer};
use crate::signal::biquad::amplitude;
use bands::Bands;
use clipper::Clipper;

/// Leaves room for what the peak estimate misses below the promised -1 dBTP.
pub(crate) const CEILING_DB: f64 = -1.2;
/// Further loudness and further work for the limiter, in decibels.
const LOUDER: f64 = 3.0;
/// No preset gets louder than this.
const LOUDEST: f64 = -9.0;
const RELEASE_MS: f64 = 120.0;
/// Shaped peaks hold more of the highest frequencies, where the peak estimate misses a little more.
const SHAPED_DB: f64 = -0.1;

impl Maximizer {
    pub(super) fn raise(self, target: Target) -> Target {
        match self {
            Self::Off => target,
            _ => Target {
                loudness: (target.loudness + LOUDER).min(LOUDEST),
                limiting: target.limiting + LOUDER,
                ..target
            },
        }
    }

    /// Apply `gain` and keep the result below `ceiling`, both as amplitudes.
    pub(crate) fn stages(self, gain: f64, ceiling: f64, rate: f64) -> Vec<Box<dyn Stage>> {
        let limiter = |gain, ceiling, release| -> Box<dyn Stage> {
            Box::new(Limiter::new(gain, ceiling, release, rate))
        };
        match self {
            Self::Off => vec![limiter(gain, ceiling, Release::steady(RELEASE_MS, rate))],
            Self::Adaptive => vec![limiter(gain, ceiling, Release::adaptive(rate))],
            Self::Clip => vec![
                Box::new(Clipper::new(gain, ceiling)),
                limiter(1.0, ceiling * amplitude(SHAPED_DB), Release::adaptive(rate)),
            ],
            Self::Bands => vec![
                Box::new(Bands::new(gain, ceiling, rate)),
                limiter(1.0, ceiling, Release::adaptive(rate)),
            ],
        }
    }
}
