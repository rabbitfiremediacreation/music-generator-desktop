//! Decides what each separated track needs. Every change is small enough to keep the mix balance.
use super::{
    chain::Stage,
    plan::{equalizer, Glue},
    preset::Correction,
    profile::Profile,
    resonance::{Resonance, Settings},
    width::{MonoBass, Width},
    Mix, Spectral,
};
use crate::signal::biquad::Band;
use std::path::{Path, PathBuf};

/// Quieter tracks only hold what leaked from the others.
const SILENT_LUFS: f64 = -45.0;
const MUD: Correction = Correction::new(2.0, 1.2, 0.0);
const CLARITY: Correction = Correction::new(-7.0, 0.0, 1.2);
const BRIGHTNESS: Correction = Correction::new(-14.0, 0.0, 1.5);
const ROOM: Correction = Correction::new(-5.0, 0.0, 3.0);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Role {
    Vocals,
    Bass,
    Drums,
    Other,
}

pub(super) const ROLES: [Role; 4] = [Role::Vocals, Role::Bass, Role::Drums, Role::Other];

impl Role {
    /// The name the separation gives this track.
    pub fn name(self) -> &'static str {
        match self {
            Self::Vocals => "vocals",
            Self::Bass => "bass",
            Self::Drums => "drums",
            Self::Other => "other",
        }
    }

    /// Where the separation puts this track.
    pub fn file(self, folder: &Path) -> PathBuf {
        folder.join(format!("{}.wav", self.name()))
    }

    /// The level change the listener asked for, in decibels.
    pub fn level(self, mix: Mix) -> f64 {
        match self {
            Self::Vocals => mix.vocals,
            Self::Bass => mix.bass,
            Self::Drums => mix.drums,
            Self::Other => mix.other,
        }
    }

    /// Nothing to do for a track that is silent or already fits.
    pub fn stages(self, profile: &Profile, spectral: Spectral, rate: f64) -> Vec<Box<dyn Stage>> {
        if profile
            .loudness
            .is_none_or(|loudness| loudness < SILENT_LUFS)
        {
            return Vec::new();
        }
        match self {
            Self::Vocals => vocals(profile, spectral, rate),
            Self::Bass => bass(profile, rate),
            Self::Drums => Resonance::stage(spectral.settings().map(Settings::halved), rate)
                .into_iter()
                .collect(),
            Self::Other => other(profile, spectral, rate),
        }
    }
}

/// Clear up the low mids, help the words and tame resonances and sibilants.
fn vocals(profile: &Profile, spectral: Spectral, rate: f64) -> Vec<Box<dyn Stage>> {
    let mut stages = equalizer(
        &[
            (Band::Mid, 300.0, MUD.gain(profile.warmth)),
            (Band::Mid, 3_500.0, CLARITY.gain(profile.presence)),
        ],
        rate,
    );
    stages.extend(Resonance::stage(spectral.settings(), rate));
    stages
}

/// Keep the lowest notes in the middle and even out the ones that boom.
fn bass(profile: &Profile, rate: f64) -> Vec<Box<dyn Stage>> {
    vec![
        Box::new(MonoBass::new(rate)),
        Box::new(Glue::new(profile.usual_peak - 4.0, 1.8, rate)),
    ]
}

/// Room and brightness belong to the accompaniment, the voice stays in front of it.
fn other(profile: &Profile, spectral: Spectral, rate: f64) -> Vec<Box<dyn Stage>> {
    let brightness = BRIGHTNESS.gain(profile.presence);
    let mut stages = equalizer(&[(Band::High, 5_000.0, brightness)], rate);
    stages.extend(Width::stage(ROOM.gain(profile.side), profile, rate));
    stages.extend(Resonance::stage(spectral.settings(), rate));
    stages
}
