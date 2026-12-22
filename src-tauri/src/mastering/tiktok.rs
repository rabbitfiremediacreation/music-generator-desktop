//! Leaves out what a second encoding at a low bitrate garbles first, so that less of it turns
//! metallic. The measurements are in docs/mastering.md under "TikTok-Optimierung".
#[cfg(test)]
mod baseline;
#[cfg(test)]
mod listening;
#[cfg(test)]
mod tests;

use super::{audio::Block, chain::Stage, width::Side, TikTok};
use crate::signal::biquad::{eq, Band, Biquad};

/// Encoders with a low bitrate drop or garble what lies above.
const HIGHEST_HZ: f64 = 16_000.0;
/// Above this frequency the side signal of `MonoHighs` fades out.
const MONO_HZ: f64 = 5_000.0;
/// The largest share of the sample rate that a filter reaches. Slower files hold nothing above it.
const REACH: f64 = 0.45;

impl TikTok {
    /// Whether the app may widen the song or one of its tracks.
    pub(super) fn widens(self) -> bool {
        self == Self::Off
    }

    /// The last stages before the limiter, which keeps the peaks they leave below its ceiling.
    pub(super) fn stages(self, rate: f64) -> Vec<Box<dyn Stage>> {
        if self == Self::Off {
            return Vec::new();
        }
        let mut stages: Vec<Box<dyn Stage>> = Vec::new();
        for filter in cut(HIGHEST_HZ, rate) {
            stages.push(Box::new(filter));
        }
        match self {
            Self::MonoHighs if holds(MONO_HZ, rate) => {
                stages.push(Box::new(Mid(Biquad::all_pass(MONO_HZ, rate))));
                for filter in cut(MONO_HZ, rate) {
                    stages.push(Box::new(Side(filter)));
                }
            }
            Self::Mono => stages.push(Box::new(Mono)),
            Self::Off | Self::FullStereo | Self::MonoHighs => {}
        }
        stages
    }
}

/// Whether a file with this sample rate holds anything worth filtering above `frequency`.
fn holds(frequency: f64, rate: f64) -> bool {
    frequency < rate * REACH
}

/// Falls by 24 dB per octave above `frequency`, where it is 6 dB down. Nothing at a rate too slow
/// to hold such highs.
fn cut(frequency: f64, rate: f64) -> impl Iterator<Item = Biquad> {
    let filters = if holds(frequency, rate) { 2 } else { 0 };
    (0..filters).map(move |_| Biquad::new(eq(Band::LowPass, frequency, 0.0, rate)))
}

/// Filters the mid signal alone. The filters of `MonoHighs` delay the side signal, and without the
/// same delay in the mid signal a sound on the left would move to the right around `MONO_HZ`.
struct Mid(Biquad);

impl Stage for Mid {
    fn process(&mut self, block: &mut Block) {
        for pair in block {
            let side = (pair[0] - pair[1]) / 2.0;
            let mut mid = [(pair[0] + pair[1]) / 2.0, 0.0];
            self.0.process(&mut mid);
            *pair = [mid[0] + side, mid[0] - side];
        }
    }
}

/// Drops the side signal.
struct Mono;

impl Stage for Mono {
    fn process(&mut self, block: &mut Block) {
        for pair in block {
            *pair = [(pair[0] + pair[1]) / 2.0; 2];
        }
    }
}
