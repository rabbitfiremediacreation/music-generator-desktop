//! Emphasizes or softens the hits of drums and instruments and the decay after them, whatever
//! their level.
use super::{
    audio::Block, chain::Stage, preset::Correction, profile::Profile, proposal::tenths,
    track_settings::within,
};
use crate::signal::biquad::amplitude;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, ops::Add};

#[cfg(test)]
mod listening;
#[cfg(test)]
mod parity;
#[cfg(test)]
mod tests;

/// The detector hears the loudest sample of this window, so that a steady tone down to 50 Hz
/// keeps a steady level instead of rippling with its waveform.
const HOLD_MS: f64 = 20.0;
/// The reference that a hit rises above follows the level this slowly, in both directions.
const ONSET_MS: f64 = 15.0;
/// The reference of the decay falls this slowly. Sounds that fade faster count as decay.
pub(super) const DECAY_MS: f64 = 150.0;
/// Smooths every change of the gain, so that it never clicks.
const SMOOTH_MS: f64 = 1.0;
/// A sound gets a share of the amount from the lower bound in decibels above or below its
/// reference on, and all of it from the upper bound on.
const SPAN_DB: (f64, f64) = (0.0, 6.0);
/// A rise this far above the onset reference starts to end the decay of the sound before, and
/// ends it at once from the upper bound on. The sampled peaks of steady tones and gentle tremolo
/// stay below the lower bound, so their decay fades smoothly.
const HIT_DB: (f64, f64) = (1.0, 6.0);
/// Below -120 dBFS nothing counts as a hit or as decay.
const SILENCE: f64 = 1e-6;
/// Envelopes below this rest at zero, so that long silence never reaches subnormal numbers.
const FLUSH: f64 = 1e-15;

/// How far hits and the decay after them rise (positive) or fall (negative), in decibels. Beyond
/// the limits, what leaked from other tracks into the drums becomes audible, see "Transienten" in
/// docs/mastering.md.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq)]
#[serde(default)]
#[schemars(deny_unknown_fields)]
pub struct Transients {
    /// The first 10 to 40 ms of every hit. In the app: "Hit attack" (German "Anschlag").
    #[schemars(range(min = Self::LIMITS.0, max = Self::LIMITS.1))]
    pub attack: f64,
    /// Sounds that fade after a hit, while they fade. In the app: "Hit sustain" (German
    /// "Ausklang").
    #[schemars(range(min = Self::LIMITS.0, max = Self::LIMITS.1))]
    pub sustain: f64,
}

impl Transients {
    pub const LIMITS: (f64, f64) = (-6.0, 4.0);
    pub const NEUTRAL: Self = Self {
        attack: 0.0,
        sustain: 0.0,
    };

    /// Whether it leaves the sound as it is.
    pub fn is_neutral(&self) -> bool {
        *self == Self::NEUTRAL
    }

    pub(super) fn valid(&self) -> bool {
        within(self.attack, Self::LIMITS) && within(self.sustain, Self::LIMITS)
    }
}

impl Add for Transients {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            attack: self.attack + other.attack,
            sustain: self.sustain + other.sustain,
        }
    }
}

/// What a preset aims for with the hits of a song or track. `crest` is the target for the usual
/// peaks above the loudness: the attack moves them towards it. The sustain moves the other way by
/// `tail` times the attack, as a sharper hit with a shorter decay stands out further.
#[derive(Clone, Copy)]
pub(super) struct Impact {
    pub crest: Correction,
    pub tail: f64,
}

impl Impact {
    pub const NONE: Self = Self {
        crest: Correction::NONE,
        tail: 0.0,
    };

    /// The amounts for a song or track measured as `profile`. One that already hits as hard as
    /// the target stays as it is, and so does silence.
    pub fn propose(self, profile: &Profile) -> Transients {
        let Some(loudness) = profile.loudness else {
            return Transients::NEUTRAL;
        };
        let attack = tenths(self.crest.gain(profile.usual_peak - loudness));
        Transients {
            attack,
            sustain: tenths(-attack * self.tail),
        }
    }
}

/// A transient shaper without delay. Both channels share one gain. It compares the level with two
/// references: one that rises slowly, which a hit leaves behind, and one that falls slowly, which
/// a decaying sound leaves behind until the next hit. Only these ratios count, so the level of a
/// sound does not.
pub(super) struct Shaper {
    amounts: Transients,
    held: Held,
    onset: f64,
    decay: f64,
    gain: f64,
    follow: f64,
    fall: f64,
    smooth: f64,
}

impl Shaper {
    pub fn stage(amounts: Transients, rate: f64) -> Option<Box<dyn Stage>> {
        (!amounts.is_neutral()).then(|| Box::new(Self::new(amounts, rate)) as Box<dyn Stage>)
    }

    fn new(amounts: Transients, rate: f64) -> Self {
        let coefficient = |ms: f64| 1.0 - (-1000.0 / (ms * rate)).exp();
        Self {
            amounts,
            held: Held::new((HOLD_MS * rate / 1000.0).round() as usize),
            onset: 0.0,
            decay: 0.0,
            gain: 0.0,
            follow: coefficient(ONSET_MS),
            fall: coefficient(DECAY_MS),
            smooth: coefficient(SMOOTH_MS),
        }
    }

    /// The gain in decibels for the next `level`.
    fn next(&mut self, level: f64) -> f64 {
        let level = self.held.next(level);
        self.onset = flushed(self.onset + (level - self.onset) * self.follow);
        self.decay = flushed(self.decayed(level));
        let wanted = self.amounts.attack * share(level, self.onset, SPAN_DB)
            + self.amounts.sustain * share(self.decay, level, SPAN_DB);
        self.gain = flushed(self.gain + (wanted - self.gain) * self.smooth);
        self.gain
    }

    /// The decay reference for `level`. It rises at once and falls slowly, but a new hit pulls it
    /// down to the level, the clearer the hit the further, and silence ends it. So a quieter hit
    /// after a loud one gets its own attack, and silence no gain.
    fn decayed(&self, level: f64) -> f64 {
        if level < SILENCE {
            return level;
        }
        let fading = level.max(self.decay + (level - self.decay) * self.fall);
        fading + (level - fading) * share(level, self.onset, HIT_DB)
    }
}

impl Stage for Shaper {
    fn process(&mut self, block: &mut Block) {
        for pair in block {
            let gain = amplitude(self.next(pair[0].abs().max(pair[1].abs())));
            *pair = pair.map(|sample| sample * gain);
        }
    }
}

/// How far `level` stands above `reference` within `span` decibels, from 0 to 1.
fn share(level: f64, reference: f64, span: (f64, f64)) -> f64 {
    let above = 20.0 * (level.max(SILENCE) / reference.max(SILENCE)).log10();
    ((above - span.0) / (span.1 - span.0)).clamp(0.0, 1.0)
}

fn flushed(value: f64) -> f64 {
    if value.abs() < FLUSH {
        0.0
    } else {
        value
    }
}

/// The loudest of the last `length` levels.
struct Held {
    length: usize,
    count: usize,
    /// Positions and levels that may still become the loudest, the loudest first.
    candidates: VecDeque<(usize, f64)>,
}

impl Held {
    fn new(length: usize) -> Self {
        Self {
            length: length.max(1),
            count: 0,
            candidates: VecDeque::new(),
        }
    }

    fn next(&mut self, level: f64) -> f64 {
        while self
            .candidates
            .back()
            .is_some_and(|(_, last)| *last <= level)
        {
            self.candidates.pop_back();
        }
        self.candidates.push_back((self.count, level));
        while self
            .candidates
            .front()
            .is_some_and(|(position, _)| position + self.length <= self.count)
        {
            self.candidates.pop_front();
        }
        self.count += 1;
        self.candidates.front().map_or(0.0, |(_, loudest)| *loudest)
    }
}
