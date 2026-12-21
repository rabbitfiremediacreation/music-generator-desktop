//! Lowers sibilants of separated vocals while vowels and words keep their level.
use super::{audio::Block, chain::Stage};
use crate::signal::biquad::{amplitude, eq, Band, Biquad};

#[cfg(test)]
mod listening;
#[cfg(test)]
mod tests;

/// The detector hears the voice above this frequency as its highs.
const SPLIT_HZ: f64 = 4_500.0;
/// The middle of the shelf that lowers the highs.
const SHELF_HZ: f64 = 6_000.0;
/// Slow enough to average over the periods of a sung tone, so bright vowels stay untouched.
const ATTACK_MS: f64 = 10.0;
const RELEASE_MS: f64 = 60.0;
const SILENCE: f64 = 1e-12;

/// Once the highs come closer to the whole voice than `threshold` decibels, the de-esser lowers
/// them by the excess times `1 - 1 / ratio`, but never by more than `limit` decibels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Settings {
    pub threshold: f64,
    pub ratio: f64,
    pub limit: f64,
}

/// A de-esser without delay. Both channels share one detector. It blends the voice with a fixed
/// shelf that lowers the highs by `limit`. Neither of the two raises a frequency, so at any fixed
/// blend the response never rises above unity. Without a blend the voice stays exactly as it was.
pub(super) struct Deesser {
    settings: Settings,
    detector: Biquad,
    shelf: Biquad,
    highs: f64,
    whole: f64,
    attack: f64,
    release: f64,
}

impl Deesser {
    pub fn stage(settings: Option<Settings>, rate: f64) -> Option<Box<dyn Stage>> {
        settings.map(|settings| Box::new(Self::new(settings, rate)) as Box<dyn Stage>)
    }

    fn new(settings: Settings, rate: f64) -> Self {
        let coefficient = |ms: f64| 1.0 - (-1000.0 / (ms * rate)).exp();
        Self {
            settings,
            detector: Biquad::new(eq(Band::HighPass, SPLIT_HZ, 0.0, rate)),
            shelf: Biquad::new(eq(Band::High, SHELF_HZ, -settings.limit, rate)),
            highs: 0.0,
            whole: 0.0,
            attack: coefficient(ATTACK_MS),
            release: coefficient(RELEASE_MS),
        }
    }

    /// Follow `power` quickly up and slowly down.
    fn follow(&self, envelope: f64, power: f64) -> f64 {
        let speed = if power > envelope {
            self.attack
        } else {
            self.release
        };
        envelope + (power - envelope) * speed
    }

    /// How much of the shelf to blend in for the current levels, from 0 to 1.
    fn blend(&self) -> f64 {
        if self.whole <= SILENCE {
            return 0.0;
        }
        let Settings {
            threshold,
            ratio,
            limit,
        } = self.settings;
        let closeness = 10.0 * (self.highs.max(SILENCE) / self.whole).log10();
        let reduction = ((closeness - threshold) * (1.0 - 1.0 / ratio)).clamp(0.0, limit);
        (1.0 - amplitude(-reduction)) / (1.0 - amplitude(-limit))
    }
}

impl Stage for Deesser {
    fn process(&mut self, block: &mut Block) {
        let power = |[left, right]: [f64; 2]| (left * left + right * right) / 2.0;
        for pair in block {
            let (mut highs, mut shelved) = (*pair, *pair);
            self.detector.process(&mut highs);
            self.shelf.process(&mut shelved);
            self.highs = self.follow(self.highs, power(highs));
            self.whole = self.follow(self.whole, power(*pair));
            let blend = self.blend();
            pair[0] += (shelved[0] - pair[0]) * blend;
            pair[1] += (shelved[1] - pair[1]) * blend;
        }
    }
}
