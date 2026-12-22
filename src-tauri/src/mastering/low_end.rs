//! Evens out low notes that rise above the target curve of the style. It never raises anything.
use super::{
    audio::Block, chain::Stage, plan::balance, profile::decibels, profile::Profile, Options,
};
use crate::signal::biquad::{amplitude, eq, Band, Biquad};

#[cfg(test)]
mod listening;
#[cfg(test)]
mod tests;

/// The low end reaches up to this frequency.
const TOP_HZ: f64 = 120.0;
/// The thirds of an octave compared with the target curve, from 31 to 125 Hz.
pub(super) const RANGE: (f64, f64) = (30.0, 126.0);
/// The middle of the shelf that lowers the low end.
const SHELF_HZ: f64 = 110.0;
/// The level follows this slowly, so the attack of a kick passes before the gain moves.
pub(super) const FOLLOW_MS: f64 = 300.0;
/// Single notes and hits of a balanced low end rise this many decibels above its average.
const TOLERANCE: f64 = 3.0;
/// The most reduction in decibels.
const LIMIT: f64 = 6.0;

/// What the low end of a song may reach, decided on the whole song.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Settings {
    /// The level of the detector in decibels above which the low end is lowered.
    threshold: f64,
    /// The share of the excess that is taken away, from 0 to 1.
    share: f64,
}

impl Settings {
    /// The settings for the song measured as `profile`, missing if the control is off or the song
    /// holds nothing to compare. The threshold is absolute, so it holds for the bass track of the
    /// song as well. What the equalizer of the whole song lowers later is left to it.
    pub fn new(profile: &Profile, options: Options) -> Option<Self> {
        let share = options.low_end.share();
        let low = profile.low?;
        let target = options.style.unwrap_or_default().curve().level(RANGE)?;
        let [bass, ..] = balance(profile, options.preset, &options.goal(&profile.spectrum));
        (share > 0.0).then(|| Self {
            threshold: low.power - (low.level - target) + TOLERANCE + (-bass).max(0.0),
            share,
        })
    }

    /// How many decibels to take away at `level`.
    fn reduction(self, level: f64) -> f64 {
        (level - self.threshold).clamp(0.0, LIMIT) * self.share
    }
}

/// The part of the sound that counts as low end.
pub(super) fn detector(rate: f64) -> Biquad {
    Biquad::new(eq(Band::LowPass, TOP_HZ, 0.0, rate))
}

/// The mean power of both channels.
pub(super) fn power([left, right]: [f64; 2]) -> f64 {
    (left * left + right * right) / 2.0
}

/// Blends the sound with a fixed shelf that lowers the low end by `LIMIT`. It has no delay, both
/// channels share one gain, and without a blend the sound stays exactly as it was.
pub(super) struct LowEnd {
    settings: Settings,
    detector: Biquad,
    shelf: Biquad,
    power: f64,
    follow: f64,
}

impl LowEnd {
    pub fn stage(settings: Option<Settings>, rate: f64) -> Option<Box<dyn Stage>> {
        settings.map(|settings| Box::new(Self::new(settings, rate)) as Box<dyn Stage>)
    }

    fn new(settings: Settings, rate: f64) -> Self {
        Self {
            settings,
            detector: detector(rate),
            shelf: Biquad::new(eq(Band::Low, SHELF_HZ, -LIMIT, rate)),
            power: 0.0,
            follow: 1.0 - (-1000.0 / (FOLLOW_MS * rate)).exp(),
        }
    }

    /// How much of the shelf to blend in, from 0 to 1.
    fn blend(&self) -> f64 {
        let reduction = self.settings.reduction(decibels(self.power));
        (1.0 - amplitude(-reduction)) / (1.0 - amplitude(-LIMIT))
    }
}

impl Stage for LowEnd {
    fn process(&mut self, block: &mut Block) {
        for pair in block {
            let (mut low, mut shelved) = (*pair, *pair);
            self.detector.process(&mut low);
            self.shelf.process(&mut shelved);
            self.power += (power(low) - self.power) * self.follow;
            let blend = self.blend();
            pair[0] += (shelved[0] - pair[0]) * blend;
            pair[1] += (shelved[1] - pair[1]) * blend;
        }
    }
}
