//! Mastering of finished songs on request. The original file never changes.
pub(crate) mod audio;
mod booming;
pub(crate) mod chain;
pub(crate) mod commands;
mod gain;
mod limiter;
mod loudness;
pub(crate) mod maximizer;
mod oversample;
mod plan;
mod preset;
mod profile;
pub(crate) mod render;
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

use serde::{Deserialize, Serialize};

/// The sound mastering aims for.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Preset {
    #[default]
    Balanced,
    Punchy,
    Warm,
    Clear,
}

/// How firmly the spectral filter lowers resonances and harsh highs.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Spectral {
    Off,
    #[default]
    Gentle,
    Strong,
}

/// How a louder master treats its peaks.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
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

/// Level changes of the separated tracks in decibels.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Mix {
    pub vocals: f64,
    pub drums: f64,
    pub bass: f64,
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

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Options {
    pub preset: Preset,
    pub spectral: Spectral,
    /// Masters from before the maximizer do not name it.
    #[serde(default)]
    pub maximizer: Maximizer,
    /// Separate the song first. Only then the mix can change.
    pub tracks: bool,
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
