//! Proposes compressor, equalizer and transients for a track from its measurements and a target.
//! The presets give the target, see `track_target.rs`, and the style moves it, see `Goal`.
use super::{
    goal::Goal,
    preset::Correction,
    profile::Profile,
    track_settings::{Band, Compressor, Equalizer, TrackSettings},
    transients::Impact,
};

/// Ratios closer to 1 change too little to be worth a compressor.
const GENTLEST: f64 = 1.05;

/// The part of the measured tone that a band follows, relative to the body of the track.
#[derive(Clone, Copy)]
pub(super) enum Measure {
    Bass,
    Warmth,
    Presence,
    Air,
}

impl Measure {
    /// The frequencies it covers in hertz. `BANDS` lists them in the order of this enum.
    #[cfg(test)]
    pub fn range(self) -> (f64, f64) {
        super::profile::tone::BANDS[self as usize]
    }

    pub fn of(self, profile: &Profile) -> f64 {
        match self {
            Self::Bass => profile.bass,
            Self::Warmth => profile.warmth,
            Self::Presence => profile.presence,
            Self::Air => profile.air,
        }
    }
}

/// What one band of the equalizer aims for.
#[derive(Clone, Copy)]
pub(super) struct Aim {
    pub measure: Measure,
    pub frequency: f64,
    pub correction: Correction,
}

/// What a track should sound like.
#[derive(Clone, Copy)]
pub(super) struct TrackTarget {
    pub low: Aim,
    pub mid: Aim,
    pub high: Aim,
    /// Usual peaks at most this many decibels above the loudness count as dense enough.
    pub crest: f64,
    /// The compressor starts this many decibels below the usual peaks.
    pub depth: f64,
    /// It lowers the usual peaks by at most this many decibels.
    pub reduction: f64,
    pub attack_ms: f64,
    pub release_ms: f64,
    /// How the hits of the track should stand out.
    pub impact: Impact,
}

/// Settings that bring a track closer to `target` and `goal`, within what the controls allow. A
/// track that already fits keeps neutral ones.
pub(super) fn propose(profile: &Profile, target: &TrackTarget, goal: &Goal) -> TrackSettings {
    let (lowest, highest) = Band::GAIN;
    let band = |aim: Aim| Band {
        frequency: aim.frequency,
        gain: tenths(goal.track(aim.correction, aim.measure, profile)).clamp(lowest, highest),
    };
    TrackSettings {
        compressor: compressor(profile, target),
        equalizer: Equalizer {
            low: band(target.low),
            mid: band(target.mid),
            high: band(target.high),
        },
        transients: target.impact.propose(profile),
    }
}

/// Compress the top `depth` decibels so that the usual peaks drop by as much as the track is more
/// dynamic than its target, see `TrackTarget`.
fn compressor(profile: &Profile, target: &TrackTarget) -> Compressor {
    let crest = profile
        .loudness
        .map_or(0.0, |loudness| profile.usual_peak - loudness);
    let reduction = (crest - target.crest).clamp(0.0, target.reduction);
    let ratio = target.depth / (target.depth - reduction);
    let (lowest, highest) = Compressor::THRESHOLD;
    Compressor {
        threshold: (crest - target.depth).clamp(lowest, highest).round(),
        ratio: if ratio < GENTLEST {
            1.0
        } else {
            tenths(ratio.min(Compressor::RATIO.1))
        },
        attack_ms: target.attack_ms,
        release_ms: target.release_ms,
    }
}

/// Round to the precision the controls show.
pub(super) fn tenths(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}
