//! The low end of a song, measured finely enough to tell its lowest notes apart.
use super::{
    super::{
        curve::BODY,
        low_end::{detector, power, RANGE},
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
pub(in crate::mastering) const STEP: f64 = 0.1;
/// The level of the body at a moment is the median of this many steps before and after it, about
/// four seconds in all. Single hits never move it, a chorus does.
const REACH: usize = 20;

#[derive(Clone, Debug, PartialEq)]
pub(in crate::mastering) struct Low {
    /// Mean level of what the detector of the low end hears, in decibels.
    pub power: f64,
    /// Level per octave compared with the body of the song.
    pub level: f64,
    /// How many decibels the body lies above its usual level in every step of `STEP` seconds. It
    /// follows the sections of the song, not its hits.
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
        self.frames += 1;
        if self.frames as f64 >= (self.envelope.powers.len() + 1) as f64 * STEP * self.rate {
            self.envelope.keep();
        }
    }

    /// The measured low end, missing for silence.
    pub fn finish(self) -> Option<Low> {
        let frames = self.frames as f64;
        Some(Low {
            level: self.low.mean(RANGE)? - self.body.mean(BODY)?,
            power: decibels(self.energy / frames),
            body: self.envelope.finish(),
        })
    }
}

/// The level of the body over time.
struct Envelope {
    filters: [Biquad; 3],
    energy: f64,
    frames: usize,
    /// Mean power of every finished step.
    powers: Vec<f64>,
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
            frames: 0,
            powers: Vec::new(),
        }
    }

    fn add(&mut self, mut pair: [f64; 2]) {
        for filter in &mut self.filters {
            filter.process(&mut pair);
        }
        self.energy += power(pair);
        self.frames += 1;
    }

    fn keep(&mut self) {
        self.powers.push(self.energy / self.frames as f64);
        (self.energy, self.frames) = (0.0, 0);
    }

    /// The medians around every step compared with their mean. Each step takes the loudest of its
    /// neighbours, so that a loud section keeps its level up to its very ends.
    fn finish(self) -> Arc<[f64]> {
        let medians: Vec<f64> = (0..self.powers.len())
            .map(|step| median(&self.powers, step))
            .collect();
        let mean = decibels(medians.iter().sum::<f64>() / medians.len() as f64);
        (0..medians.len())
            .map(|step| {
                let loudest = around(&medians, step, 1)
                    .iter()
                    .copied()
                    .fold(0.0, f64::max);
                decibels(loudest) - mean
            })
            .collect()
    }
}

/// The values up to `reach` steps before and after `step`.
fn around(values: &[f64], step: usize, reach: usize) -> &[f64] {
    &values[step.saturating_sub(reach)..(step + reach + 1).min(values.len())]
}

fn median(powers: &[f64], step: usize) -> f64 {
    let mut nearby = around(powers, step, REACH).to_vec();
    let middle = nearby.len() / 2;
    *nearby.select_nth_unstable_by(middle, f64::total_cmp).1
}
