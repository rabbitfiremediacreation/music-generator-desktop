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

/// The neutral style leaves the preset as it was before target curves existed, measurement
/// included. Every other style measures on the smoothed spectrum, the same way as its target
/// curve, and keeps per measure the level of its curve and of the neutral curve. `support` holds
/// the bands that both the target curve and the song have.
pub(super) enum Goal {
    Preset,
    Curve {
        levels: [Option<(f64, f64)>; 4],
        reach: f64,
        support: Box<Curve>,
    },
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

    /// The goal of any target curve, a measured one too. Target, neutral curve and song are
    /// compared only in the bands that both the target and `spectrum` hold.
    pub fn curve(target: &Curve, amount: Amount, spectrum: &Curve) -> Self {
        let target = target.within(spectrum);
        let neutral = Style::Neutral.curve().within(&target);
        Self::Curve {
            levels: BANDS.map(|range| target.level(range).zip(neutral.level(range))),
            reach: REACH * amount.share(),
            support: Box::new(target),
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
            .map_or(0.0, |(target, neutral)| target - neutral)
    }

    fn levels(&self, measure: Measure) -> Option<(f64, f64)> {
        match self {
            Self::Preset => None,
            Self::Curve { levels, .. } => levels[measure as usize],
        }
    }

    /// The gain of the preset towards its shifted target and the step of the style beyond it, on
    /// top of what other filters already give the band `before`. Only a band that completes
    /// others keeps a rest too small to hear on its own. Where the target curve says nothing about
    /// a band that the song has, the band stays as it is.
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
        let Self::Curve { reach, support, .. } = self else {
            return correction.gain(measure.of(profile) + before);
        };
        if profile.spectrum.level(measure.range()).is_none() {
            return correction.gain(before);
        }
        let (Some(level), Some((target, neutral))) = (
            profile.spectrum.within(support).level(measure.range()),
            self.levels(measure),
        ) else {
            return 0.0;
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

/// The step a style adds beyond the limits of the preset. It goes only in the direction of
/// `shift`, at most as far as `shift` or `reach`, and never further than `distance`, how far the
/// band lies from where it aims, minus `taken`, the step the filters already take that way.
fn beyond(distance: f64, taken: f64, shift: f64, reach: f64) -> f64 {
    let direction = shift.signum();
    let left = direction * distance - (direction * taken).max(0.0);
    direction * left.clamp(0.0, shift.abs().min(reach))
}
