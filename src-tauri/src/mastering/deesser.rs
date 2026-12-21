//! Lowers sibilants of separated vocals while vowels and words keep their level.
use super::{audio::Block, chain::Stage};
use crate::signal::biquad::{amplitude, eq, Band, Biquad};

#[cfg(test)]
mod listening;
#[cfg(test)]
mod tests;

/// Sibilants lie above this frequency, the body of the voice below.
const SPLIT_HZ: f64 = 4_500.0;
const ATTACK_MS: f64 = 1.0;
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

/// A split-band de-esser without delay. Both channels share one detector.
pub(super) struct Deesser {
    settings: Settings,
    split: Biquad,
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
            split: Biquad::new(eq(Band::HighPass, SPLIT_HZ, 0.0, rate)),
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

    /// The share of the highs to take away for the current levels.
    fn share(&self) -> f64 {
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
        1.0 - amplitude(-reduction)
    }
}

impl Stage for Deesser {
    fn process(&mut self, block: &mut Block) {
        let power = |[left, right]: [f64; 2]| (left * left + right * right) / 2.0;
        for pair in block {
            let mut highs = *pair;
            self.split.process(&mut highs);
            self.highs = self.follow(self.highs, power(highs));
            self.whole = self.follow(self.whole, power(*pair));
            let share = self.share();
            pair[0] -= highs[0] * share;
            pair[1] -= highs[1] * share;
        }
    }
}
