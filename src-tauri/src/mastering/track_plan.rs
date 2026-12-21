//! Decides what each separated track needs: its compressor and equalizer from the listener or
//! the proposal, and a few fixed stages that keep the mix in balance.
use super::{
    chain::Stage,
    deesser::Deesser,
    plan::{equalizer, Compression},
    preset::Correction,
    profile::Profile,
    resonance::{Resonance, Settings},
    track_settings::{TrackSettings, Treatment},
    width::{MonoBass, Width},
    Mix, Spectral,
};
use crate::signal::biquad::Band;
use std::path::{Path, PathBuf};

/// Quieter tracks only hold what leaked from the others.
const SILENT_LUFS: f64 = -45.0;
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

    /// The settings of this track in `treatment`, missing if it follows the proposal.
    pub fn settings(self, treatment: &Treatment) -> Option<TrackSettings> {
        match self {
            Self::Vocals => treatment.vocals,
            Self::Bass => treatment.bass,
            Self::Drums => treatment.drums,
            Self::Other => treatment.other,
        }
    }

    /// The stages for `settings`, where `makeup` restores the loudness the compressor takes away.
    pub fn stages(
        self,
        profile: &Profile,
        settings: &TrackSettings,
        makeup: f64,
        spectral: Spectral,
        rate: f64,
    ) -> Vec<Box<dyn Stage>> {
        let mut stages = tone(settings, rate);
        stages.extend(compressor(profile, settings, makeup, rate));
        stages.extend(self.balance(profile, spectral, rate));
        stages
    }

    /// Stages that keep the mix in balance whatever the listener chose, with the spectral filter
    /// and, on the vocals, its de-esser.
    fn balance(self, profile: &Profile, spectral: Spectral, rate: f64) -> Vec<Box<dyn Stage>> {
        let mut stages: Vec<Box<dyn Stage>> = match self {
            Self::Bass => vec![Box::new(MonoBass::new(rate))],
            Self::Other => Width::stage(ROOM.gain(profile.side), profile, rate)
                .into_iter()
                .collect(),
            Self::Vocals | Self::Drums => Vec::new(),
        };
        let resonance = match self {
            Self::Bass => None,
            Self::Drums => spectral.settings().map(Settings::halved),
            Self::Vocals | Self::Other => spectral.settings(),
        };
        stages.extend(Resonance::stage(resonance, rate));
        if self == Self::Vocals {
            stages.extend(Deesser::stage(spectral.deesser(), rate));
        }
        stages
    }
}

/// Whether a track holds nothing but what leaked from the others.
pub(super) fn silent(profile: &Profile) -> bool {
    profile
        .loudness
        .is_none_or(|loudness| loudness < SILENT_LUFS)
}

/// The equalizer of a track: shelves for lows and highs, a bell for the mids.
pub(super) fn tone(settings: &TrackSettings, rate: f64) -> Vec<Box<dyn Stage>> {
    let bands = &settings.equalizer;
    equalizer(
        &[
            (Band::Low, bands.low.frequency, bands.low.gain),
            (Band::Mid, bands.mid.frequency, bands.mid.gain),
            (Band::High, bands.high.frequency, bands.high.gain),
        ],
        rate,
    )
}

/// The compressor of a track, with its threshold above the loudness of the track.
pub(super) fn compressor(
    profile: &Profile,
    settings: &TrackSettings,
    makeup: f64,
    rate: f64,
) -> Option<Box<dyn Stage>> {
    let compressor = settings.compressor;
    let loudness = profile.loudness?;
    compressor.active().then(|| {
        Box::new(Compression::new(
            loudness + compressor.threshold,
            compressor.ratio,
            (compressor.attack_ms, compressor.release_ms),
            makeup,
            rate,
        )) as Box<dyn Stage>
    })
}
