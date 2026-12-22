//! What the tone of a song or of one of its tracks aims for: the target of the preset, moved onto
//! the target curve of the style, and the range the style gets beyond the limits of the preset.
use super::{
    curve::Curve,
    preset::{audible, Correction},
    profile::{tone::BANDS, Profile},
    proposal::Measure,
    style::Amount,
    Style,
};

/// How far a style reaches beyond the limits of the preset at full amount, in decibels.
const REACH: f64 = 3.0;

/// Where the filters for bass, warmth, presence and air change a song, in hertz. That is wider than
/// where they measure: both filters for the highs raise everything up to the top.
const FILTERED: [(f64, f64); 4] = [
    (0.0, 250.0),
    (60.0, 1_600.0),
    (2_500.0, f64::INFINITY),
    (4_000.0, f64::INFINITY),
];

/// The neutral style leaves the preset as it was before target curves existed, measurement
/// included. Every other style measures on the smoothed spectrum, the same way as its target
/// curve, and keeps per measure the levels to compare.
pub(super) enum Goal {
    Preset,
    Curve {
        levels: [Option<Levels>; 4],
        reach: f64,
        /// An own curve leaves a band without levels alone. Every style knows all bands, so there
        /// only the song can lack one, and the preset decides.
        own: bool,
    },
}

/// The levels of a song or track, its target curve and the neutral curve where one measure is taken.
#[derive(Clone, Copy)]
pub(super) struct Levels {
    song: f64,
    target: f64,
    neutral: f64,
}

impl Levels {
    /// The same distances with the neutral curve at `neutral`.
    fn moved(self, neutral: f64) -> Self {
        let by = neutral - self.neutral;
        Self {
            song: self.song + by,
            target: self.target + by,
            neutral,
        }
    }
}

/// Where the step beyond the limits of the preset ends.
enum Toward {
    /// The target curve: a song on its curve stays as it is.
    Curve,
    /// The shifted target of the preset: a track has no curve of its own.
    Target,
}

impl Goal {
    /// The goal of `style` with `amount` for a song or track with the smoothed `spectrum`.
    pub fn new(style: Style, amount: Amount, spectrum: &Curve) -> Self {
        match style {
            Style::Neutral => Self::Preset,
            style => Self::curve(&style.curve(), amount, spectrum),
        }
    }

    /// The goal of a target curve that covers every band. All curves keep only the bands that
    /// `spectrum` holds, so they cover the same frequencies.
    pub fn curve(target: &Curve, amount: Amount, spectrum: &Curve) -> Self {
        let neutral = Style::Neutral.curve().within(spectrum);
        Self::Curve {
            levels: levels(spectrum, &target.within(spectrum), &neutral),
            reach: REACH * amount.share(),
            own: false,
        }
    }

    /// The goal of a measured curve, which may lack bands that the song holds. All curves are
    /// compared in their common bands and related to the same part of the body, then moved to where
    /// the whole neutral curve lies, because the presets are tuned to that. A filter acts only
    /// where the curve knows every band of the song that it changes.
    pub fn own(target: &Curve, amount: Amount, spectrum: &Curve) -> Self {
        let target = target.within(spectrum).relative();
        let song = spectrum.within(&target).relative();
        let whole = Style::Neutral.curve();
        let neutral = whole.within(&target).relative();
        let mut levels = levels(&song, &target, &neutral);
        for ((levels, range), filtered) in levels.iter_mut().zip(BANDS).zip(FILTERED) {
            *levels = levels
                .filter(|_| target.covers(spectrum, filtered))
                .zip(whole.level(range))
                .map(|(levels, neutral)| levels.moved(neutral));
        }
        Self::Curve {
            levels,
            reach: REACH * amount.share(),
            own: true,
        }
    }

    /// The gain for one band of the whole song.
    pub fn sum(&self, correction: Correction, measure: Measure, profile: &Profile) -> f64 {
        self.gain(correction, measure, profile, None, Toward::Curve)
    }

    /// The gain for the band of the whole song that completes what another filter already gives
    /// it, `before`. With a style even a small rest stays, because the other filter is audible
    /// anyway, so a stronger style never moves both bands together less.
    pub fn rest(
        &self,
        correction: Correction,
        measure: Measure,
        profile: &Profile,
        before: f64,
    ) -> f64 {
        self.gain(correction, measure, profile, Some(before), Toward::Curve)
    }

    /// The gain for one band of a track. A band the preset switches off stays off, because it
    /// would mostly raise what leaked in from other tracks. With a style the gain is cut to tenths
    /// towards zero, so that rounding never takes it past its reach.
    pub fn track(&self, correction: Correction, measure: Measure, profile: &Profile) -> f64 {
        match self {
            Self::Preset => self.gain(correction, measure, profile, None, Toward::Target),
            Self::Curve { .. } if correction.is_off() => 0.0,
            Self::Curve { .. } => {
                let gain = self.gain(correction, measure, profile, None, Toward::Target);
                (gain * 10.0).trunc() / 10.0
            }
        }
    }

    /// How far the target curve lies above the neutral curve where `measure` is taken. The tone
    /// of every preset is tuned to the neutral curve, so this moves it onto the target curve and
    /// keeps its character on top.
    #[cfg(test)]
    pub fn shift(&self, measure: Measure) -> f64 {
        self.levels(measure)
            .map_or(0.0, |levels| levels.target - levels.neutral)
    }

    fn levels(&self, measure: Measure) -> Option<Levels> {
        match self {
            Self::Preset => None,
            Self::Curve { levels, .. } => levels[measure as usize],
        }
    }

    /// The gain of the preset towards its shifted target and the step of the style beyond it, on
    /// top of what other filters already give the band `before`. Only a band that completes
    /// others keeps a rest too small to hear on its own.
    fn gain(
        &self,
        correction: Correction,
        measure: Measure,
        profile: &Profile,
        before: Option<f64>,
        toward: Toward,
    ) -> f64 {
        let completes = before.is_some();
        let before = before.unwrap_or_default();
        let Self::Curve { reach, own, .. } = self else {
            return correction.gain(measure.of(profile) + before);
        };
        let Some(Levels {
            song: level,
            target,
            neutral,
        }) = self.levels(measure)
        else {
            return if *own { 0.0 } else { correction.gain(before) };
        };
        let shift = target - neutral;
        let shifted = correction.shifted(shift);
        let within = shifted.clamped(level + before);
        let distance = match toward {
            Toward::Curve => target - level,
            Toward::Target => shifted.distance(level),
        };
        let gain = within + beyond(distance, within + before, shift, *reach);
        if completes {
            gain
        } else {
            audible(gain)
        }
    }
}

/// What to compare per measure, where all three curves have a level.
fn levels(song: &Curve, target: &Curve, neutral: &Curve) -> [Option<Levels>; 4] {
    BANDS.map(|range| {
        Some(Levels {
            song: song.level(range)?,
            target: target.level(range)?,
            neutral: neutral.level(range)?,
        })
    })
}

/// The step a style adds beyond the limits of the preset. It goes only in the direction of
/// `shift`, at most as far as `shift` or `reach`, and never further than `distance`, how far the
/// band lies from where it aims, minus `taken`, the step the filters already take that way.
fn beyond(distance: f64, taken: f64, shift: f64, reach: f64) -> f64 {
    let direction = shift.signum();
    let left = direction * distance - (direction * taken).max(0.0);
    direction * left.clamp(0.0, shift.abs().min(reach))
}
