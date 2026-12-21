//! Target values of the presets. The corrections still depend on what a song lacks.
use super::{curve::Curve, proposal::Measure, Preset, Style};

/// Move a measured level towards a target by at most `cut` or `boost` decibels.
#[derive(Clone, Copy)]
pub(super) struct Correction {
    target: f64,
    cut: f64,
    boost: f64,
}

/// Corrections below this many decibels are not worth a filter.
const AUDIBLE: f64 = 0.3;

impl Correction {
    pub const NONE: Self = Self::new(0.0, 0.0, 0.0);

    pub const fn new(target: f64, cut: f64, boost: f64) -> Self {
        Self { target, cut, boost }
    }

    /// The same correction towards a target that lies `by` decibels higher.
    pub const fn shifted(self, by: f64) -> Self {
        Self {
            target: self.target + by,
            ..self
        }
    }

    pub fn gain(self, measured: f64) -> f64 {
        let gain = (self.target - measured).clamp(-self.cut, self.boost);
        if gain.abs() < AUDIBLE {
            0.0
        } else {
            gain
        }
    }
}

/// How far `curve` lies above the neutral curve where `measure` is taken. The tone of every preset
/// is tuned to the neutral curve, so this moves it onto `curve` and keeps its character on top.
pub(super) fn offset(curve: &Curve, measure: Measure) -> f64 {
    let range = measure.range();
    curve
        .level(range)
        .zip(Style::Neutral.curve().level(range))
        .map_or(0.0, |(level, neutral)| level - neutral)
}

/// Tone and width are relative to the body of the song, see `Profile`.
pub(super) struct Target {
    pub bass: Correction,
    pub warmth: Correction,
    pub presence: Correction,
    pub air: Correction,
    pub side: Correction,
    /// The compressor works on everything this far above the average loudness.
    pub threshold: f64,
    pub ratio: f64,
    pub loudness: f64,
    /// How far the limiter may lower the loudest hundredth of the song.
    pub limiting: f64,
}

const BALANCED: Target = Target {
    bass: Correction::NONE,
    warmth: Correction::new(0.0, 1.5, 0.0),
    presence: Correction::new(-5.0, 0.0, 3.0),
    air: Correction::new(-7.0, 0.0, 2.0),
    side: Correction::new(-7.5, 0.0, 5.0),
    threshold: 4.0,
    ratio: 1.8,
    loudness: -14.0,
    limiting: 2.5,
};

impl Preset {
    pub(super) fn target(self) -> Target {
        match self {
            Self::Balanced => BALANCED,
            Self::Punchy => Target {
                bass: Correction::new(11.0, 0.0, 3.5),
                warmth: Correction::new(-1.0, 2.0, 0.0),
                threshold: 1.0,
                ratio: 2.5,
                loudness: -11.5,
                limiting: 4.0,
                ..BALANCED
            },
            Self::Warm => Target {
                bass: Correction::new(8.0, 0.0, 1.5),
                warmth: Correction::new(6.0, 0.0, 2.5),
                presence: Correction::new(-9.0, 3.0, 0.0),
                air: Correction::new(-12.0, 3.0, 0.0),
                ratio: 1.5,
                ..BALANCED
            },
            Self::Clear => Target {
                warmth: Correction::new(-3.0, 3.0, 0.0),
                presence: Correction::new(-2.0, 0.0, 4.0),
                air: Correction::new(-3.0, 0.0, 3.0),
                ratio: 1.5,
                ..BALANCED
            },
        }
    }
}
