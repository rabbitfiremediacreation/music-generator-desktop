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
            Self::MonoHighs => {
                for filter in cut(MONO_HZ, rate) {
                    stages.push(Box::new(Side(filter)));
                }
            }
            Self::Mono => stages.push(Box::new(Mono)),
            Self::Off | Self::FullStereo => {}
        }
        stages
    }
}

/// Falls by 24 dB per octave above `frequency`, where it is 6 dB down. Nothing at a rate too slow
/// to hold such highs.
fn cut(frequency: f64, rate: f64) -> impl Iterator<Item = Biquad> {
    let filters = if frequency < rate * REACH { 2 } else { 0 };
    (0..filters).map(move |_| Biquad::new(eq(Band::LowPass, frequency, 0.0, rate)))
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
