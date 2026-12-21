//! The tonal balance as a curve. A smoothed long-term spectrum of a song and a target curve of a
//! style share this shape, so any measured curve can serve as a target.
use super::profile::decibels;
use serde::{Deserialize, Serialize};

/// Thirds of an octave around 1 kHz, from 31 Hz to 16 kHz.
pub(super) const BANDS: usize = 28;
const LOWEST: i32 = -15;
/// The body of a song, see `Profile`.
pub(super) const BODY: (f64, f64) = (500.0, 2_500.0);

/// Level of every band in decibels compared with the body, as power per octave: pink noise lies
/// at 0 dB everywhere. A band is missing where a song holds no signal or its sample rate ends.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Curve([Option<f64>; BANDS]);

impl Curve {
    /// The curve through `level` at the center of every band, shifted so that its body lies at
    /// 0 dB.
    pub fn from_fn(level: impl Fn(f64) -> Option<f64>) -> Self {
        Self::through(level).relative()
    }

    /// This curve shifted so that its body lies at 0 dB.
    pub fn relative(self) -> Self {
        self.relative_to(&self)
    }

    /// This curve shifted like `song` when its body moves to 0 dB.
    pub fn relative_to(self, song: &Self) -> Self {
        let body = song.level(BODY);
        Self(
            self.0
                .map(|level| level.zip(body).map(|(level, body)| level - body)),
        )
    }

    /// The mean of several curves in decibels, so that each counts the same in every band. A band
    /// that one of them lacks stays out: taken from the others alone it could step away from its
    /// neighbors.
    pub fn mean(curves: &[Self]) -> Self {
        Self(std::array::from_fn(|band| {
            let sum: f64 = curves
                .iter()
                .map(|curve| curve.0[band])
                .sum::<Option<f64>>()?;
            (!curves.is_empty()).then(|| sum / curves.len() as f64)
        }))
        .relative()
    }

    /// This curve without the bands below `floor`.
    pub fn above(&self, floor: f64) -> Self {
        Self(self.0.map(|level| level.filter(|level| *level >= floor)))
    }

    /// The curve through `level` at the center of every band, as it is.
    pub fn through(level: impl Fn(f64) -> Option<f64>) -> Self {
        Self(std::array::from_fn(|band| level(center(band))))
    }

    /// The level of the bands whose centers lie within `from` and `to`, averaged as power.
    pub fn level(&self, (from, to): (f64, f64)) -> Option<f64> {
        let powers: Vec<f64> = (0..BANDS)
            .filter(|&band| (from..=to).contains(&center(band)))
            .filter_map(|band| self.0[band])
            .map(|level| 10f64.powf(level / 10.0))
            .collect();
        (!powers.is_empty()).then(|| decibels(powers.iter().sum::<f64>() / powers.len() as f64))
    }

    /// This curve in the bands that `support` holds, so that both cover the same frequencies.
    pub fn within(&self, support: &Self) -> Self {
        Self(std::array::from_fn(|band| {
            self.0[band].filter(|_| support.0[band].is_some())
        }))
    }

    /// This curve without the bands above the body that `upper` lacks, the levels where every band
    /// ends. A band filled only in part, up to the cutoff of a codec or a sample rate, tells
    /// nothing about its upper end.
    pub fn filled(&self, upper: &Self) -> Self {
        Self(std::array::from_fn(|band| {
            self.0[band].filter(|_| center(band) <= BODY.1 || upper.0[band].is_some())
        }))
    }

    /// Whether this curve knows every band between `from` and `to` that `song` holds.
    pub fn covers(&self, song: &Self, (from, to): (f64, f64)) -> bool {
        (0..BANDS)
            .filter(|&band| (from..=to).contains(&center(band)))
            .all(|band| self.0[band].is_some() || song.0[band].is_none())
    }

    /// Whether every level lies within `most` decibels of the body.
    pub fn stays_within(&self, most: f64) -> bool {
        self.0.iter().flatten().all(|level| level.abs() <= most)
    }

    /// Whether both curves have the same bands with levels at most `most` decibels apart.
    pub fn equals(&self, other: &Self, most: f64) -> bool {
        self.0
            .iter()
            .zip(other.0)
            .all(|(own, other)| match (own, other) {
                (Some(own), Some(other)) => (own - other).abs() <= most,
                (own, other) => own.is_none() && other.is_none(),
            })
    }

    /// How far this curve lies above `target` in every band that both have.
    #[cfg(test)]
    pub fn deviation(&self, target: &Self) -> Self {
        Self(std::array::from_fn(|band| {
            self.0[band].zip(target.0[band]).map(|(own, aim)| own - aim)
        }))
    }

    /// Center frequency and level of every band.
    #[cfg(test)]
    pub fn bands(&self) -> impl Iterator<Item = (f64, Option<f64>)> + '_ {
        self.0
            .iter()
            .enumerate()
            .map(|(band, &level)| (center(band), level))
    }
}

/// The center of a band in hertz.
pub(super) fn center(band: usize) -> f64 {
    1_000.0 * 2f64.powf(f64::from(LOWEST + band as i32) / 3.0)
}

/// Where the band around `center` begins and ends in hertz.
pub(super) fn edges(center: f64) -> (f64, f64) {
    let half = 2f64.powf(1.0 / 6.0);
    (center / half, center * half)
}
