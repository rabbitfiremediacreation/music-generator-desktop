//! Evens out low notes that rise above the target curve of the style. It never raises anything.
use super::{
    audio::Block,
    chain::Stage,
    curve::Curve,
    plan::balance,
    profile::{decibels, Profile, STEP},
    Options,
};
use crate::signal::biquad::{amplitude, eq, Band, Biquad};
use std::{collections::VecDeque, sync::Arc};

#[cfg(test)]
mod baseline;
#[cfg(test)]
mod listening;
#[cfg(test)]
mod own_curve;
#[cfg(test)]
mod tests;

/// The low end reaches up to this frequency.
const TOP_HZ: f64 = 120.0;
/// The thirds of an octave compared with the target curve, from 31 to 125 Hz.
pub(super) const RANGE: (f64, f64) = (30.0, 126.0);
/// The middle of the shelf that lowers the low end.
const SHELF_HZ: f64 = 110.0;
/// The short-term level covers one period of the lowest notes, so that a steady note keeps a
/// steady level.
const WINDOW_MS: f64 = 25.0;
/// The level rises this slowly, so the attack of a kick passes before the gain moves.
pub(super) const RISE_MS: f64 = 300.0;
/// It falls this fast, so that the next note starts without the reduction of a loud one before.
const FALL_MS: f64 = 3.0;
/// Single notes and hits of a balanced low end rise this many decibels above its average.
const TOLERANCE: f64 = 3.0;
/// The most reduction in decibels.
const LIMIT: f64 = 6.0;

/// What the low end of a song may reach, decided on the whole song.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Settings {
    /// The level of the detector in decibels above which the low end is lowered.
    threshold: f64,
    /// The share of the excess that is taken away, from 0 to 1.
    share: f64,
    /// See `Low::body`.
    body: Arc<[f64]>,
}

impl Settings {
    /// The settings for the song measured as `profile`, missing if the control is off or the song
    /// holds nothing to compare. They describe the whole song, so they hold for its bass track as
    /// well. What the equalizer of the whole song lowers later is left to it.
    pub fn new(profile: &Profile, options: Options) -> Option<Self> {
        let share = options.low_end.share();
        let low = profile.low.as_ref()?;
        let excess = excess(profile, options)?;
        let [bass, ..] = balance(profile, options.preset, &options.goal(&profile.spectrum));
        (share > 0.0).then(|| Self {
            threshold: low.power - excess + TOLERANCE + (-bass).max(0.0),
            share,
            body: low.body.clone(),
        })
    }

    /// How many decibels to take away at `level`, `seconds` after the start of the song.
    fn reduction(&self, level: f64, seconds: f64) -> f64 {
        (level - self.threshold - self.lift(seconds)).clamp(0.0, LIMIT) * self.share
    }

    /// How far a louder section lifts the threshold, blended between the middles of two steps. A
    /// quieter one never lowers it, so bass or kick on their own may stay as loud as in the rest
    /// of the song.
    fn lift(&self, seconds: f64) -> f64 {
        let position = (seconds / STEP - 0.5).max(0.0);
        let at = |index: usize| self.body.get(index).or(self.body.last()).copied();
        let index = position as usize;
        at(index).zip(at(index + 1)).map_or(0.0, |(before, after)| {
            (before + (after - before) * position.fract()).max(0.0)
        })
    }
}

/// How many decibels the low end of a song lies above its target curve. An own curve comes from the
/// smoothed spectrum of songs, which reads the lowest notes too low. It is compared with the same
/// spectrum of this song, so that the error cancels out. Without every band of the low end that the
/// song holds, an own curve says nothing about it.
fn excess(profile: &Profile, options: Options) -> Option<f64> {
    let Some(own) = options.curve else {
        let target = options.style.unwrap_or_default().curve().level(RANGE)?;
        return Some(profile.low.as_ref()?.level - target);
    };
    let song = &profile.spectrum;
    let level = |curve: Curve| curve.relative().level(RANGE);
    let known = own.levels.covers(song, RANGE);
    let (song, target) = (song.within(&own.levels), own.levels.within(song));
    level(song)
        .zip(level(target))
        .filter(|_| known)
        .map(|(song, target)| song - target)
}

/// The part of the sound that counts as low end.
pub(super) fn detector(rate: f64) -> Biquad {
    Biquad::new(eq(Band::LowPass, TOP_HZ, 0.0, rate))
}

/// The mean power of both channels.
pub(super) fn power([left, right]: [f64; 2]) -> f64 {
    (left * left + right * right) / 2.0
}

/// Follows the level of the low end: slowly up, quickly down.
struct Follower {
    detector: Biquad,
    window: VecDeque<f64>,
    sum: f64,
    power: f64,
    rise: f64,
    fall: f64,
}

impl Follower {
    fn new(rate: f64) -> Self {
        let coefficient = |ms: f64| 1.0 - (-1000.0 / (ms * rate)).exp();
        let length = (WINDOW_MS * rate / 1000.0).round().max(1.0) as usize;
        Self {
            detector: detector(rate),
            window: VecDeque::from(vec![0.0; length]),
            sum: 0.0,
            power: 0.0,
            rise: coefficient(RISE_MS),
            fall: coefficient(FALL_MS),
        }
    }

    /// The level in decibels after the next frame.
    fn next(&mut self, mut pair: [f64; 2]) -> f64 {
        self.detector.process(&mut pair);
        let newest = power(pair);
        self.sum += newest - self.window.pop_front().unwrap_or_default();
        self.window.push_back(newest);
        let recent = self.sum.max(0.0) / self.window.len() as f64;
        let speed = if recent > self.power {
            self.rise
        } else {
            self.fall
        };
        self.power += (recent - self.power) * speed;
        decibels(self.power)
    }
}

/// Blends the sound with a fixed shelf that lowers the low end by `LIMIT`. It has no delay, both
/// channels share one gain, and without a blend the sound stays exactly as it was.
pub(super) struct LowEnd {
    settings: Settings,
    follower: Follower,
    shelf: Biquad,
    frame: u64,
    rate: f64,
}

impl LowEnd {
    /// The stage for the song or its bass track from frame `start` on.
    pub fn stage(settings: Option<Settings>, start: u64, rate: f64) -> Option<Box<dyn Stage>> {
        settings.map(|settings| Box::new(Self::new(settings, start, rate)) as Box<dyn Stage>)
    }

    fn new(settings: Settings, start: u64, rate: f64) -> Self {
        Self {
            settings,
            follower: Follower::new(rate),
            shelf: Biquad::new(eq(Band::Low, SHELF_HZ, -LIMIT, rate)),
            frame: start,
            rate,
        }
    }

    /// How many decibels to take away from the next frame.
    fn reduction(&mut self, pair: [f64; 2]) -> f64 {
        let level = self.follower.next(pair);
        let seconds = self.frame as f64 / self.rate;
        self.frame += 1;
        self.settings.reduction(level, seconds)
    }
}

impl Stage for LowEnd {
    fn process(&mut self, block: &mut Block) {
        for pair in block {
            let mut shelved = *pair;
            self.shelf.process(&mut shelved);
            let blend = (1.0 - amplitude(-self.reduction(*pair))) / (1.0 - amplitude(-LIMIT));
            pair[0] += (shelved[0] - pair[0]) * blend;
            pair[1] += (shelved[1] - pair[1]) * blend;
        }
    }
}
