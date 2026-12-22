//! What mastering needs to know about a song before it changes anything.
mod cutoff;
mod low;
mod peaks;
mod sides;
pub(super) mod tone;

use super::{audio::Block, curve::Curve, loudness::Loudness};
use low::LowMeter;
pub(super) use low::{Low, STEP};
use peaks::Peaks;
use sides::Sides;
use tone::Tone;

/// All values are in decibels, the balance of tone and sides is relative.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Profile {
    /// Missing for silence.
    pub loudness: Option<f64>,
    pub true_peak: f64,
    /// Only one in a hundred windows peaks higher.
    pub usual_peak: f64,
    /// Level per octave compared with the body of the song.
    pub bass: f64,
    pub warmth: f64,
    pub presence: f64,
    pub air: f64,
    /// The smoothed long-term spectrum.
    pub spectrum: Curve,
    /// The low end, missing for silence and very short songs.
    pub low: Option<Low>,
    /// How many decibels each band of the song lies above the noise of a 16-bit file, before
    /// anything is related to the body.
    pub clearance: Curve,
    /// Where the song ends in hertz: at the cutoff of a codec or at the end of its sample rate.
    pub top: f64,
    /// Side compared with mid above the bass, over the whole song and in its widest passages.
    pub side: f64,
    pub widest: f64,
}

pub(super) struct Meter {
    loudness: Loudness,
    peaks: Peaks,
    tone: Tone,
    low: LowMeter,
    sides: Sides,
}

impl Meter {
    pub fn new(rate: f64, channels: u16) -> Self {
        Self {
            loudness: Loudness::new(rate, channels),
            peaks: Peaks::new(rate),
            tone: Tone::new(rate),
            low: LowMeter::new(rate),
            sides: Sides::new(rate),
        }
    }

    pub fn add(&mut self, block: &Block) {
        self.loudness.add(block);
        for pair in block {
            self.peaks.add(*pair);
            self.tone.add(*pair);
            self.low.add(*pair);
            self.sides.add(*pair);
        }
    }

    pub fn finish(mut self) -> Profile {
        let (usual_peak, true_peak) = self.peaks.finish();
        let (side, widest) = self.sides.finish();
        let low = self.low.finish();
        let ([bass, warmth, presence, air], spectrum, clearance, top) = self.tone.finish();
        Profile {
            loudness: self.loudness.integrated(),
            true_peak,
            usual_peak,
            bass,
            warmth,
            presence,
            air,
            spectrum,
            low,
            clearance,
            top,
            side,
            widest,
        }
    }
}

/// The value below which the given share of all sorted values lies.
fn quantile(values: &mut [f64], share: f64) -> Option<f64> {
    values.sort_by(f64::total_cmp);
    let last = values.len().checked_sub(1)?;
    Some(values[(last as f64 * share) as usize])
}

/// Decibels of a power, with a floor for silence.
pub(super) fn decibels(power: f64) -> f64 {
    10.0 * power.max(1e-20).log10()
}
