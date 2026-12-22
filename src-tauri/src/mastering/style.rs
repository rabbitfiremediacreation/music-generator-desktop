//! Musical styles and their target curves of the tonal balance. Each curve is computed from three
//! parameters, see "Zielkurven" in docs/mastering.md.
mod detection;
#[cfg(test)]
mod tests;

use super::curve::Curve;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The style whose tonal balance a master aims for.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Style {
    /// Suits every song. The presets are tuned to it.
    #[default]
    Neutral,
    Pop,
    /// Electronic and club music.
    Electronic,
    Rock,
    HipHop,
    Acoustic,
}

/// How strongly an optional part of mastering acts, in percent.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema, Serialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct Amount(#[schemars(range(max = 100))] pub u8);

impl Default for Amount {
    fn default() -> Self {
        Self(50)
    }
}

impl Amount {
    pub(super) const OFF: Self = Self(0);

    /// What options from before a control existed stand for.
    pub(super) fn off() -> Self {
        Self::OFF
    }

    pub(super) fn valid(self) -> bool {
        self.0 <= 100
    }

    /// The amount as a share between 0 and 1.
    pub(super) fn share(self) -> f64 {
        f64::from(self.0) / 100.0
    }
}

/// A target curve as parameters. It follows pink noise up to `PIVOT` and falls by `tilt` decibels
/// per octave above, with `low` decibels more in the bass and `high` more in the air.
struct Shape {
    tilt: f64,
    low: f64,
    high: f64,
}

/// Where the highs begin to fall, in hertz.
const PIVOT: f64 = 2_000.0;
/// Where `low` and `high` take half effect, in hertz.
const LOW_CORNER: f64 = 120.0;
const HIGH_CORNER: f64 = 8_000.0;

impl Shape {
    fn level(&self, frequency: f64) -> f64 {
        self.tilt * (frequency / PIVOT).log2().max(0.0)
            + self.low / (1.0 + (frequency / LOW_CORNER).powi(2))
            + self.high / (1.0 + (HIGH_CORNER / frequency).powi(2))
    }
}

impl Style {
    /// The target curve of this style, with its body at 0 dB.
    pub(super) fn curve(self) -> Curve {
        let shape = self.shape();
        Curve::from_fn(|frequency| Some(shape.level(frequency)))
    }

    fn shape(self) -> Shape {
        let (tilt, low, high) = match self {
            Self::Neutral => (-2.5, 2.0, 0.0),
            Self::Pop => (-2.0, 3.0, 1.0),
            Self::Electronic => (-2.5, 5.0, 1.0),
            Self::Rock => (-2.0, 1.0, -2.0),
            Self::HipHop => (-3.0, 6.0, -0.5),
            Self::Acoustic => (-2.5, 0.0, 0.5),
        };
        Shape { tilt, low, high }
    }
}
