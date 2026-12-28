//! Adds harmonics of the range from 2.5 to 8 kHz to the air above it, whatever its level. An
//! equalizer can only raise highs that a song already has.
mod band;
#[cfg(test)]
mod parity;
#[cfg(test)]
mod tests;

use super::{
    audio::Block,
    chain::Stage,
    delay::{Average, Delay, Pair},
    oversample::{Decimator, Interpolator, DELAY},
    profile::Profile,
    style::Amount,
};
use crate::signal::biquad::amplitude;
use band::{BandPass, Fade};

/// How much louder the air gets at full strength, in decibels.
const MOST_DB: f64 = 8.0;
/// The range that decides how strong the harmonics get and the air that they fill, in hertz.
const SOURCE: (f64, f64) = (3_000.0, 8_000.0);
const AIR: (f64, f64) = (9_000.0, 16_000.0);
/// How the band before and the band behind the curve fade in and out, in hertz.
const SOURCE_FADES: (Fade, Fade) = ((2_000.0, 2_800.0), (7_500.0, 9_000.0));
const HARMONICS_FADES: (Fade, Fade) = ((4_800.0, 6_200.0), (18_500.0, 20_000.0));
/// The air of the harmonics below their source at a gain of one, in decibels per octave. Nearly the
/// same for all music, as the curve always gets the same level.
const YIELD_DB: f64 = -17.3;
/// Air further below the source counts as this strong. Otherwise a song without any air would get
/// next to no harmonics.
const LEAST_AIR_DB: f64 = -20.0;

/// Enough oversampling to keep every harmonic from folding back.
const PHASES: usize = 8;
/// Levels follow the mean of this window, twice in a row.
const WINDOW_SECONDS: f64 = 0.025;
/// Below -80 dBFS harmonics fade out with their source.
const FLOOR: f64 = 1e-4;
/// The shape of the curve. The bias adds even harmonics to the odd ones.
const DRIVE: f64 = 1.2;
const BIAS: f64 = 0.35;
/// The part of the curve that is still its input, for a source at the usual level.
const INPUT: f64 = 0.63;

/// The gain of the harmonics at which the air of a song measured as `profile` rises by `amount`.
/// Zero without an amount or a source.
pub(super) fn gain(profile: &Profile, amount: Option<Amount>) -> f64 {
    let spectrum = &profile.even.spectrum;
    let Some((amount, source)) = amount.zip(spectrum.level(SOURCE)) else {
        return 0.0;
    };
    let air = spectrum.level(AIR).unwrap_or(f64::NEG_INFINITY) - source;
    let added = 10_f64.powf(MOST_DB * amount.share() / 10.0) - 1.0;
    added.sqrt() * amplitude(air.max(LEAST_AIR_DB) - YIELD_DB)
}

/// Brings the source to a steady level, bends it at a multiple of the sample rate, and adds only
/// what is new and lies in the highs, at the level that the source had.
pub(super) struct Exciter {
    gain: f64,
    source: BandPass,
    waiting: Delay,
    level: [Average; 2],
    points: Interpolator<PHASES>,
    samples: Decimator<PHASES>,
    levels: Delay,
    harmonics: BandPass,
    dry: Delay,
}

impl Exciter {
    /// Nothing for a gain of zero.
    pub fn stage(gain: f64, rate: f64) -> Option<Box<dyn Stage>> {
        (gain > 0.0).then(|| Box::new(Self::new(gain, rate)) as Box<dyn Stage>)
    }

    fn new(gain: f64, rate: f64) -> Self {
        let window = (WINDOW_SECONDS * rate).round() as usize;
        let source = BandPass::new(SOURCE_FADES, rate);
        let harmonics = BandPass::new(HARMONICS_FADES, rate);
        let latency = source.latency() + window - 1 + 2 * DELAY + harmonics.latency();
        Self {
            gain,
            source,
            waiting: Delay::new(window - 1),
            level: [0; 2].map(|_| Average::new(window)),
            points: Interpolator::new(),
            samples: Decimator::new(),
            levels: Delay::new(2 * DELAY),
            harmonics,
            dry: Delay::new(latency),
        }
    }

    /// The harmonics of the frame `latency` frames ago.
    fn harmonics(&mut self, pair: Pair) -> Pair {
        let source = self.source.process(pair);
        let power = self
            .level
            .iter_mut()
            .fold(source.map(|sample| sample * sample), |power, average| {
                average.process(power)
            });
        let level = power.map(|power| power.max(0.0).sqrt() + FLOOR);
        let source = self.waiting.process(source);
        let points = self
            .points
            .add([0, 1].map(|side| source[side] / level[side]));
        let bent = self
            .samples
            .add(points.map(|channel| channel.map(|point| bent(point.into()) as f32)));
        let level = self.levels.process(level);
        self.harmonics
            .process([0, 1].map(|side| bent[side] * level[side]))
    }
}

/// What the curve adds to a point.
fn bent(point: f64) -> f64 {
    (DRIVE * (point + BIAS)).tanh() - (DRIVE * BIAS).tanh() - INPUT * point
}

impl Stage for Exciter {
    fn latency(&self) -> usize {
        self.dry.frames()
    }

    fn process(&mut self, block: &mut Block) {
        for pair in block {
            let harmonics = self.harmonics(*pair);
            let dry = self.dry.process(*pair);
            *pair = [0, 1].map(|side| dry[side] + self.gain * harmonics[side]);
        }
    }
}
