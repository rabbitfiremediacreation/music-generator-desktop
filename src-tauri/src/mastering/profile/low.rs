//! The low end of a song, measured finely enough to tell its lowest notes apart.
use super::{
    super::low_end::{detector, power, RANGE},
    decibels,
    tone::Tone,
};
use crate::signal::biquad::{eq, Band, Biquad};

/// The spectrum of the low end is taken at about this sample rate, which gives bins of 1.5 Hz.
const RATE: f64 = 3_000.0;
/// Removes what would fold back into the low end at that rate.
const ALIAS_HZ: f64 = 400.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::mastering) struct Low {
    /// Mean level of what the detector of the low end hears, in decibels.
    pub power: f64,
    /// Level per octave compared with the body of the song.
    pub level: f64,
}

pub(super) struct LowMeter {
    detector: Biquad,
    alias: [Biquad; 2],
    spectrum: Tone,
    step: usize,
    frames: usize,
    energy: f64,
}

impl LowMeter {
    pub fn new(rate: f64) -> Self {
        let step = (rate / RATE).floor().max(1.0);
        Self {
            detector: detector(rate),
            alias: [(); 2].map(|_| Biquad::new(eq(Band::LowPass, ALIAS_HZ, 0.0, rate))),
            spectrum: Tone::new(rate / step),
            step: step as usize,
            frames: 0,
            energy: 0.0,
        }
    }

    pub fn add(&mut self, pair: [f64; 2]) {
        let (mut low, mut smooth) = (pair, pair);
        self.detector.process(&mut low);
        self.energy += power(low);
        for filter in &mut self.alias {
            filter.process(&mut smooth);
        }
        if self.frames.is_multiple_of(self.step) {
            self.spectrum.add(smooth);
        }
        self.frames += 1;
    }

    /// The low end next to `body`, the level per octave of the body of the same song. Missing for
    /// silence and for songs too short to measure.
    pub fn finish(self, body: Option<f64>) -> Option<Low> {
        let level = self.spectrum.mean(RANGE)? - body?;
        Some(Low {
            power: decibels(self.energy / self.frames as f64),
            level,
        })
    }
}
