//! Lowers a frequency range only while it gets too loud, such as a harsh voice in loud passages or
//! single booming notes. It never raises anything and stays off until someone sets a band.
use super::{audio::Block, chain::Stage, track_plan::Role, track_settings::within};
use crate::stems::dsp::dynamic_eq::{BandSettings, DynamicBand, Response};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub(crate) mod commands;
#[cfg(test)]
mod listening;
#[cfg(test)]
mod parity;
mod proposal;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod track_listening;

/// Bands closer to the end of the sample rate than this share of it have no room for their filter.
const HIGHEST: f64 = 0.45;

/// One range that gets quieter while it is too loud.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, Serialize, PartialEq)]
#[schemars(deny_unknown_fields)]
pub struct DynamicEqBand {
    /// The middle of the range in hertz. In the app: "Frequency" (German "Frequenz").
    #[schemars(range(min = Self::FREQUENCY.0, max = Self::FREQUENCY.1))]
    pub frequency: f64,
    /// How narrow the range is: 1 spans about 1.4 octaves, 4 about a third of one. In the app:
    /// "Q (width)" (German "Güte (Breite)").
    #[schemars(range(min = Self::Q.0, max = Self::Q.1))]
    pub q: f64,
    /// The peak level of the range in decibels compared with the loudness of the song or track.
    /// Only what rises above it gets quieter. In the app: "Threshold from loudness" (German
    /// "Schwelle zur Lautheit").
    #[schemars(range(min = Self::THRESHOLD.0, max = Self::THRESHOLD.1))]
    pub threshold: f64,
    /// The most decibels taken away. In the app: "Most reduction" (German "Höchste Absenkung").
    #[schemars(range(min = Self::REDUCTION.0, max = Self::REDUCTION.1))]
    pub reduction: f64,
}

impl DynamicEqBand {
    /// The control of the low end takes care of everything below.
    pub const FREQUENCY: (f64, f64) = (100.0, 12_000.0);
    pub const Q: (f64, f64) = (0.5, 4.0);
    pub const THRESHOLD: (f64, f64) = (-40.0, 12.0);
    /// As far as the equalizer of a track may go down, see "Grenzen" in docs/mastering.md.
    pub const REDUCTION: (f64, f64) = (0.0, 6.0);

    fn valid(&self) -> bool {
        within(self.frequency, Self::FREQUENCY)
            && within(self.q, Self::Q)
            && within(self.threshold, Self::THRESHOLD)
            && within(self.reduction, Self::REDUCTION)
    }

    /// Whether it changes sound with this sample rate at all.
    fn active(&self, rate: f64) -> bool {
        self.reduction > 0.0 && self.frequency < rate * HIGHEST
    }

    fn filter(&self, loudness: f64, rate: f64) -> DynamicBand {
        let settings = BandSettings {
            frequency_hz: self.frequency,
            threshold_db: loudness + self.threshold,
            reduction_db: self.reduction,
        };
        DynamicBand::new(settings, Response::eq(self.q), rate)
    }
}

/// The bands of one track or of the whole song, a list of at most three.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(try_from = "Vec<DynamicEqBand>", into = "Vec<DynamicEqBand>")]
pub struct DynamicEqBands([Option<DynamicEqBand>; Self::MOST]);

impl DynamicEqBands {
    pub const MOST: usize = 3;
    pub const NONE: Self = Self([None; Self::MOST]);

    /// The stage for sound with this `loudness`, missing without a band that changes anything.
    pub(super) fn stage(&self, loudness: Option<f64>, rate: f64) -> Option<Box<dyn Stage>> {
        let loudness = loudness?;
        let bands: Vec<_> = (self.0.iter().flatten())
            .filter(|band| band.active(rate))
            .map(|band| band.filter(loudness, rate))
            .collect();
        (!bands.is_empty()).then(|| Box::new(DynamicEqualizer(bands)) as Box<dyn Stage>)
    }

    fn valid(&self) -> bool {
        self.0.iter().flatten().all(DynamicEqBand::valid)
    }
}

impl FromIterator<DynamicEqBand> for DynamicEqBands {
    /// Keeps the first `MOST` bands.
    fn from_iter<T: IntoIterator<Item = DynamicEqBand>>(bands: T) -> Self {
        let mut bands = bands.into_iter();
        Self(std::array::from_fn(|_| bands.next()))
    }
}

impl TryFrom<Vec<DynamicEqBand>> for DynamicEqBands {
    type Error = String;

    fn try_from(bands: Vec<DynamicEqBand>) -> Result<Self, String> {
        if bands.len() > Self::MOST {
            return Err(format!("at most {} bands", Self::MOST));
        }
        Ok(bands.into_iter().collect())
    }
}

impl From<DynamicEqBands> for Vec<DynamicEqBand> {
    fn from(bands: DynamicEqBands) -> Self {
        bands.0.into_iter().flatten().collect()
    }
}

/// Dynamic equalizer, off without bands. In the app: "Dynamic EQ" (German "Dynamischer EQ") under
/// "Advanced" ("Erweitert"). Each band lowers its range only while it is louder than its threshold,
/// for example a voice that turns harsh when it gets loud. `song` treats the whole song, the others
/// single tracks and only with `tracks`. Take the values from `propose_master`, or leave it out
/// unless the user asks for it.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq)]
#[serde(default)]
#[schemars(deny_unknown_fields)]
pub struct DynamicEq {
    #[schemars(with = "Vec<DynamicEqBand>", length(max = DynamicEqBands::MOST))]
    pub song: DynamicEqBands,
    #[schemars(with = "Vec<DynamicEqBand>", length(max = DynamicEqBands::MOST))]
    pub vocals: DynamicEqBands,
    #[schemars(with = "Vec<DynamicEqBand>", length(max = DynamicEqBands::MOST))]
    pub drums: DynamicEqBands,
    #[schemars(with = "Vec<DynamicEqBand>", length(max = DynamicEqBands::MOST))]
    pub bass: DynamicEqBands,
    #[schemars(with = "Vec<DynamicEqBand>", length(max = DynamicEqBands::MOST))]
    pub other: DynamicEqBands,
}

impl DynamicEq {
    pub const OFF: Self = Self {
        song: DynamicEqBands::NONE,
        vocals: DynamicEqBands::NONE,
        drums: DynamicEqBands::NONE,
        bass: DynamicEqBands::NONE,
        other: DynamicEqBands::NONE,
    };

    pub fn is_off(&self) -> bool {
        *self == Self::OFF
    }

    pub(super) fn valid(&self) -> bool {
        [self.song, self.vocals, self.drums, self.bass, self.other]
            .iter()
            .all(DynamicEqBands::valid)
    }

    /// The bands of one separated track.
    pub(super) fn track(&self, role: Role) -> DynamicEqBands {
        match role {
            Role::Vocals => self.vocals,
            Role::Drums => self.drums,
            Role::Bass => self.bass,
            Role::Other => self.other,
        }
    }
}

/// Takes the excess out of every band in turn. Both channels share one detector, there is no delay,
/// and below the thresholds the sound stays exactly as it was.
struct DynamicEqualizer(Vec<DynamicBand>);

impl Stage for DynamicEqualizer {
    fn process(&mut self, block: &mut Block) {
        for pair in block {
            for band in &mut self.0 {
                band.process(pair, 1.0);
            }
        }
    }
}
