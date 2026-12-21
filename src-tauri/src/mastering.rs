//! Mastering of finished songs on request. The original file never changes.
pub(crate) mod audio;
mod booming;
pub(crate) mod chain;
pub(crate) mod commands;
mod gain;
mod level;
mod limiter;
mod loudness;
mod loudness_target;
pub(crate) mod maximizer;
mod oversample;
mod plan;
mod preset;
mod profile;
mod reach;
pub(crate) mod render;
pub(crate) mod requests;
pub(crate) mod resonance;
pub(crate) mod separation;
pub(crate) mod store;
mod track_plan;
mod tracks;
mod true_peak;
mod width;
pub(crate) mod work;

#[cfg(test)]
mod tests;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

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
