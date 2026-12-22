//! Compressor, equalizer and transients of each separated track, as people and agents set them.
//! The limits keep what leaked from other tracks inaudible, see "Getrennte Spuren" in
//! docs/mastering.md.
use super::transients::Transients;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Holds the loud passages of a track together. The track keeps its loudness, because the
/// compressor makes up for what it takes away.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, Serialize, PartialEq)]
#[schemars(deny_unknown_fields)]
pub struct Compressor {
    /// Decibels above the loudness of the track at which compression starts. In the app:
    /// "Threshold above track loudness" (German "Schwelle über Spurlautheit").
    #[schemars(range(min = Self::THRESHOLD.0, max = Self::THRESHOLD.1))]
    pub threshold: f64,
    /// 1 leaves the track as it is. In the app: "Compression" (German "Kompression").
    #[schemars(range(min = Self::RATIO.0, max = Self::RATIO.1))]
    pub ratio: f64,
    /// Milliseconds until compression sets in. In the app: "Attack".
    #[schemars(range(min = Self::ATTACK_MS.0, max = Self::ATTACK_MS.1))]
    pub attack_ms: f64,
    /// Milliseconds until compression lets go. In the app: "Release".
    #[schemars(range(min = Self::RELEASE_MS.0, max = Self::RELEASE_MS.1))]
    pub release_ms: f64,
}

impl Compressor {
    pub const THRESHOLD: (f64, f64) = (0.0, 20.0);
    pub const RATIO: (f64, f64) = (1.0, 4.0);
    pub const ATTACK_MS: (f64, f64) = (1.0, 100.0);
    pub const RELEASE_MS: (f64, f64) = (20.0, 1000.0);

    /// Whether it changes the track at all.
    pub fn active(&self) -> bool {
        self.ratio > 1.0
    }

    fn valid(&self) -> bool {
        within(self.threshold, Self::THRESHOLD)
            && within(self.ratio, Self::RATIO)
            && within(self.attack_ms, Self::ATTACK_MS)
            && within(self.release_ms, Self::RELEASE_MS)
    }
}

/// One band of the equalizer.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, Serialize, PartialEq)]
#[schemars(deny_unknown_fields)]
pub struct Band {
    /// Hertz, each band has its own range. In the app: "Frequency" (German "Frequenz").
    pub frequency: f64,
    /// Decibels, the control that carries the name of the band in the app.
    #[schemars(range(min = Band::GAIN.0, max = Band::GAIN.1))]
    pub gain: f64,
}

impl Band {
    pub const GAIN: (f64, f64) = (-6.0, 3.0);

    fn valid(&self, frequencies: (f64, f64)) -> bool {
        within(self.frequency, frequencies) && within(self.gain, Self::GAIN)
    }
}

/// Shelves for the lows and highs and a bell for the mids.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, Serialize, PartialEq)]
#[schemars(deny_unknown_fields)]
pub struct Equalizer {
    /// Shelf from 30 to 500 Hz. In the app: "Lows" (German "Tiefen").
    pub low: Band,
    /// Bell from 150 to 8000 Hz. In the app: "Mids" (German "Mitten").
    pub mid: Band,
    /// Shelf from 1500 to 16000 Hz. In the app: "Highs" (German "Höhen").
    pub high: Band,
}

impl Equalizer {
    pub const LOW_HZ: (f64, f64) = (30.0, 500.0);
    pub const MID_HZ: (f64, f64) = (150.0, 8_000.0);
    pub const HIGH_HZ: (f64, f64) = (1_500.0, 16_000.0);

    fn valid(&self) -> bool {
        self.low.valid(Self::LOW_HZ)
            && self.mid.valid(Self::MID_HZ)
            && self.high.valid(Self::HIGH_HZ)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, Serialize, PartialEq)]
#[schemars(deny_unknown_fields)]
pub struct TrackSettings {
    pub compressor: Compressor,
    pub equalizer: Equalizer,
    /// Only the drums shape their hits. Missing means neutral.
    #[serde(default, skip_serializing_if = "Transients::is_neutral")]
    pub transients: Transients,
}

impl TrackSettings {
    fn valid(&self) -> bool {
        self.compressor.valid() && self.equalizer.valid() && self.transients.valid()
    }
}

/// Compressor, equalizer and transients of the separated tracks, only with `tracks`. In the app:
/// "Treat tracks" (German "Spuren bearbeiten"). A missing track follows the proposal of the app,
/// which measures the track and looks at the preset. After a master, `result.treatment` tells what
/// every track got.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq)]
#[serde(default)]
#[schemars(deny_unknown_fields)]
pub struct Treatment {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vocals: Option<TrackSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drums: Option<TrackSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bass: Option<TrackSettings>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other: Option<TrackSettings>,
}

impl Treatment {
    /// Every track follows the proposal.
    pub const AUTOMATIC: Self = Self {
        vocals: None,
        drums: None,
        bass: None,
        other: None,
    };

    /// Whether every track follows the proposal.
    pub fn is_automatic(&self) -> bool {
        *self == Self::AUTOMATIC
    }

    /// Whether every track lies within the limits and only the drums shape their transients.
    pub(super) fn valid(&self) -> bool {
        let others = [self.vocals, self.bass, self.other];
        self.drums.iter().all(TrackSettings::valid)
            && others
                .iter()
                .flatten()
                .all(|settings| settings.valid() && settings.transients.is_neutral())
    }
}

pub(super) fn within(value: f64, (lowest, highest): (f64, f64)) -> bool {
    (lowest..=highest).contains(&value)
}
