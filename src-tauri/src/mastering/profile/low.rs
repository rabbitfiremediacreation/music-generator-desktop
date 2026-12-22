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
use std::{f64::consts::TAU, sync::Arc};

/// The spectrum of the low end is taken at about this sample rate, which gives bins of 1.5 Hz.
const RATE: f64 = 3_000.0;
/// Removes what would fold back into the low end at that rate.
const ALIAS_HZ: f64 = 400.0;
/// Seconds between two values of `Low::body`.
pub(in crate::mastering) const STEP: f64 = 0.1;
/// The body is averaged over this many steps, four seconds, so that the beats of any tempo even
/// out.
const WINDOW: usize = 40;

#[derive(Clone, Debug, PartialEq)]
pub(in crate::mastering) struct Low {
    /// Mean level of what the detector of the low end hears, in decibels.
    pub power: f64,
    /// Level per octave compared with the body of the song.
    pub level: f64,
    /// How many decibels the body lies above its mean in every step of `STEP` seconds. It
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

    /// The level of every step compared with the mean of all. Each step takes the loudest window
    /// that contains it. A section as long as the window keeps its level up to its very ends, and
    /// the seconds around it lie rather too high than too low.
    fn finish(self) -> Arc<[f64]> {
        let steps = self.powers.len();
        let mean = decibels(self.powers.iter().sum::<f64>() / steps as f64);
        let length = WINDOW.min(steps).max(1);
        let windows: Vec<f64> = self.powers.windows(length).map(weighted).collect();
        (0..steps)
            .map(|step| {
                let containing = (step + 1).saturating_sub(length)..(step + 1).min(windows.len());
                let loudest = windows[containing].iter().copied().fold(0.0, f64::max);
                decibels(loudest) - mean
            })
            .collect()
    }
}

/// The mean of `powers` with Hann weights, so that a beat enters and leaves smoothly. A single power
/// is its own mean.
fn weighted(powers: &[f64]) -> f64 {
    if let [power] = powers {
        return *power;
    }
    let turn = TAU / powers.len() as f64;
    let weight = |step: usize| 1.0 - (turn * (step as f64 + 0.5)).cos();
    let sum: f64 = (powers.iter().enumerate())
        .map(|(step, power)| power * weight(step))
        .sum();
    sum / powers.len() as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_clip_of_one_step_lies_at_its_own_mean() {
        for steps in 1..4 {
            let envelope = Envelope {
                powers: vec![0.01; steps],
                ..Envelope::new(44_100.0)
            };
            let body = envelope.finish();
            assert!(body.iter().all(|level| level.abs() < 1e-9), "{body:?}");
        }
    }
}
