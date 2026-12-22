//! The low end of a song, measured finely enough to tell its lowest notes apart.
use super::{
    super::{
        curve::BODY,
        low_end::{detector, power, RANGE, RISE_MS},
    },
    decibels,
    tone::Tone,
};
use crate::signal::biquad::{eq, Band, Biquad};
use std::sync::Arc;

/// The spectrum of the low end is taken at about this sample rate, which gives bins of 1.5 Hz.
const RATE: f64 = 3_000.0;
/// Removes what would fold back into the low end at that rate.
const ALIAS_HZ: f64 = 400.0;
/// Seconds between two values of `Low::body`.
pub(in crate::mastering) const STEP: f64 = 0.01;

#[derive(Clone, Debug, PartialEq)]
pub(in crate::mastering) struct Low {
    /// Mean level of what the detector of the low end hears, in decibels.
    pub power: f64,
    /// Level per octave compared with the body of the song.
    pub level: f64,
    /// How many decibels the body lies above its mean every `STEP` seconds. It follows the song as
    /// slowly as the detector of the low end rises.
    pub body: Arc<[f64]>,
}

pub(super) struct LowMeter {
    rate: f64,
    detector: Biquad,
    alias: [Biquad; 2],
    low: Tone,
    body: Tone,
    step: usize,
    frames: usize,
    energy: f64,
    envelope: Envelope,
}

impl LowMeter {
    pub fn new(rate: f64) -> Self {
        let step = (rate / RATE).floor().max(1.0);
        Self {
            rate,
            detector: detector(rate),
            alias: [(); 2].map(|_| Biquad::new(eq(Band::LowPass, ALIAS_HZ, 0.0, rate))),
            low: Tone::overlapping(rate / step),
            body: Tone::overlapping(rate),
            step: step as usize,
            frames: 0,
            energy: 0.0,
            envelope: Envelope::new(rate),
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
            self.low.add(smooth);
        }
        self.body.add(pair);
        self.envelope.add(pair);
        if self.frames as f64 >= self.envelope.levels.len() as f64 * STEP * self.rate {
            self.envelope.keep();
        }
        self.frames += 1;
    }

    /// The measured low end, missing for silence.
    pub fn finish(self) -> Option<Low> {
        let frames = self.frames as f64;
        Some(Low {
            level: self.low.mean(RANGE)? - self.body.mean(BODY)?,
            power: decibels(self.energy / frames),
            body: self.envelope.finish(frames),
        })
    }
}

/// The level of the body over time.
struct Envelope {
    filters: [Biquad; 3],
    energy: f64,
    power: f64,
    follow: f64,
    levels: Vec<f64>,
}

impl Envelope {
    fn new(rate: f64) -> Self {
        let (from, to) = BODY;
        let bands = [
            (Band::HighPass, from),
            (Band::HighPass, from),
            (Band::LowPass, to),
        ];
        Self {
            filters: bands.map(|(band, hz)| Biquad::new(eq(band, hz, 0.0, rate))),
            energy: 0.0,
            power: 0.0,
            follow: 1.0 - (-1000.0 / (RISE_MS * rate)).exp(),
            levels: Vec::new(),
        }
    }

    fn add(&mut self, mut pair: [f64; 2]) {
        for filter in &mut self.filters {
            filter.process(&mut pair);
        }
        let power = power(pair);
        self.energy += power;
        self.power += (power - self.power) * self.follow;
    }

    fn keep(&mut self) {
        self.levels.push(decibels(self.power));
    }

    /// The kept levels compared with the mean over all `frames`.
    fn finish(self, frames: f64) -> Arc<[f64]> {
        let mean = decibels(self.energy / frames);
        self.levels.iter().map(|level| level - mean).collect()
    }
}
