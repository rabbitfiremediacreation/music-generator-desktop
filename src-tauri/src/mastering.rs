//! Mastering of finished songs on request. The original file never changes.
pub(crate) mod audio;
#[cfg(test)]
mod bleed;
mod booming;
pub(crate) mod chain;
pub(crate) mod commands;
mod curve;
mod decision;
mod deesser;
mod excerpt;
mod gain;
mod goal;
pub(crate) mod latest_request;
mod level;
mod limiter;
mod loudness;
mod loudness_target;
mod low_end;
mod makeup;
pub(crate) mod maximizer;
mod memo;
mod oversample;
pub(crate) mod own_curves;
mod plan;
mod preset;
mod preview;
mod profile;
mod proposal;
mod reach;
pub(crate) mod render;
pub(crate) mod requests;
pub(crate) mod resonance;
pub(crate) mod separation;
mod song_tracks;
pub(crate) mod store;
mod style;
mod track_plan;
mod track_settings;
mod track_target;
mod tracks;
mod transients;
mod true_peak;
mod width;
pub(crate) mod work;

#[cfg(test)]
mod balance_tests;
#[cfg(test)]
mod curve_listening;
#[cfg(test)]
mod listening;
#[cfg(test)]
mod preview_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod track_tests;

use crate::types::Song;
use goal::Goal;
pub use own_curves::OwnCurve;
use profile::Profile;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
pub use style::{Amount, Style};
pub use track_settings::{Band, Compressor, Equalizer, TrackSettings, Treatment};
pub use transients::Transients;

/// The sound mastering aims for.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Preset {
    /// Rounds off tone, width and loudness without drawing attention.
    #[default]
    Balanced,
    /// Strong bass, denser and louder.
    Punchy,
    /// More body in the low mids, softer highs.
    Warm,
    /// Tidy mids, more detail and air.
    Clear,
}

/// How firmly the spectral filter lowers resonances and harsh highs.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Spectral {
    Off,
    #[default]
    Gentle,
    Strong,
}

/// How a louder master treats its peaks.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Maximizer {
    #[default]
    Off,
    /// Recovers quickly after a single peak.
    Adaptive,
    /// Rounds off short peaks.
    Clip,
    /// Lowers only the range that causes a peak.
    Bands,
}

/// How loud a master gets. A target other than `Preset` is aimed for within half a LU, with as
/// much limiting as it takes up to a cap, and the result tells how hard the limiter had to work.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LoudnessTarget {
    /// The loudness of the preset, raised by the maximizer. It stays quieter where the limiter
    /// would have to work too hard.
    #[default]
    Preset,
    /// -14 LUFS at -1 dBTP, where Spotify plays music by default.
    Streaming,
    /// -16 LUFS at -1 dBTP, a guide value of the app for Sound Check in Apple Music.
    Apple,
    /// -9 LUFS at -2 dBTP, as loud as dense club and pop releases.
    Loud,
}

/// Level changes of the separated tracks in decibels. They apply only with `tracks`.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq)]
#[serde(default)]
#[schemars(deny_unknown_fields)]
pub struct Mix {
    #[schemars(range(min = -Self::MOST, max = Self::MOST))]
    pub vocals: f64,
    #[schemars(range(min = -Self::MOST, max = Self::MOST))]
    pub drums: f64,
    #[schemars(range(min = -Self::MOST, max = Self::MOST))]
    pub bass: f64,
    #[schemars(range(min = -Self::MOST, max = Self::MOST))]
    pub other: f64,
}

impl Mix {
    const MOST: f64 = 3.0;

    fn valid(self) -> bool {
        [self.vocals, self.drums, self.bass, self.other]
            .iter()
            .all(|level| level.abs() <= Self::MOST)
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq)]
pub struct Options {
    #[serde(default)]
    pub preset: Preset,
    /// The style whose target curve the tonal balance follows. Missing, the app detects it from
    /// the style, prompt and caption of the song. A finished master names the style it used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
    /// A curve computed from songs, in place of a style.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curve: Option<OwnCurve>,
    /// How far the style or own curve may reach beyond the limits of the preset, in percent: at 100 up to
    /// 3 dB per band. The neutral style ignores it.
    #[serde(default)]
    pub style_amount: Amount,
    /// How firmly notes below about 120 Hz that rise above the target curve are
    /// lowered, in percent, by at most 6 dB. At 0 the control is off. A low end that fits stays as
    /// it is. With separated tracks it acts on the bass, otherwise on the whole song.
    #[serde(default = "Amount::off")]
    #[schemars(default = "Amount::default")]
    pub low_end: Amount,
    #[serde(default)]
    pub spectral: Spectral,
    #[serde(default)]
    pub maximizer: Maximizer,
    #[serde(default)]
    pub loudness: LoudnessTarget,
    /// Separate the song first and treat its tracks one by one. Only then the mix can change.
    pub tracks: bool,
    #[serde(default)]
    pub mix: Mix,
    #[serde(default, skip_serializing_if = "Treatment::is_automatic")]
    pub treatment: Treatment,
    /// Set by the app from the song, never by people or agents: the song was requested without
    /// vocals, so its vocal track only holds what leaked from the others.
    #[serde(skip)]
    #[schemars(skip)]
    pub instrumental: bool,
}

impl Options {
    /// Whether every value lies within its limits.
    pub(crate) fn valid(&self) -> bool {
        self.mix.valid()
            && self.treatment.valid()
            && self.style_amount.valid()
            && self.low_end.valid()
            && self.curve.is_none_or(|curve| curve.valid())
    }

    /// These options for `song`, with what the app knows about it: whether it was requested
    /// without vocals and, unless a style or an own curve was chosen, its style.
    pub(crate) fn for_song(self, song: &Song) -> Self {
        Self {
            instrumental: song.is_instrumental(),
            style: match self.curve {
                Some(_) => None,
                None => self.style.or_else(|| Some(Style::of(song))),
            },
            ..self
        }
    }

    /// What the tone of a song or track measured as `profile` aims for.
    fn goal(&self, profile: &Profile) -> Goal {
        match self.curve {
            Some(curve) => Goal::own(&curve.levels, self.style_amount, &profile.even.spectrum),
            None => Goal::new(
                self.style.unwrap_or_default(),
                self.style_amount,
                &profile.spectrum,
            ),
        }
    }
}

/// What a master was made from.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    Tracks,
    Stereo,
    /// Stereo because the separation failed.
    Fallback,
}
