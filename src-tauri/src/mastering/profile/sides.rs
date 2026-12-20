//! Stereo width above the bass, measured in passages that are not much quieter than the rest.
use super::{decibels, quantile};
use crate::signal::biquad::{eq, Band, Biquad};

const BASS_HZ: f64 = 120.0;
const PASSAGE_SECONDS: f64 = 0.4;
const SILENCE: f64 = 1e-20;

pub(super) struct Sides {
    high_pass: Biquad,
    length: usize,
    filled: usize,
    current: [f64; 2],
    passages: Vec<[f64; 2]>,
}

impl Sides {
    pub fn new(rate: f64) -> Self {
        Self {
            high_pass: Biquad::new(eq(Band::HighPass, BASS_HZ, 0.0, rate)),
            length: (rate * PASSAGE_SECONDS) as usize,
            filled: 0,
            current: [0.0; 2],
            passages: Vec::new(),
        }
    }

    pub fn add(&mut self, mut pair: [f64; 2]) {
        self.high_pass.process(&mut pair);
        self.current[0] += (pair[0] + pair[1]).powi(2);
        self.current[1] += (pair[0] - pair[1]).powi(2);
        self.filled += 1;
        if self.filled == self.length {
            self.passages.push(std::mem::take(&mut self.current));
            self.filled = 0;
        }
    }

    /// Side compared with mid over the whole song and in its widest passages.
    pub fn finish(mut self) -> (f64, f64) {
        self.passages.push(self.current);
        let [mid, side] = self.passages.iter().fold([SILENCE; 2], |sum, part| {
            [sum[0] + part[0], sum[1] + part[1]]
        });
        let gate = (mid + side) / self.passages.len() as f64 / 10.0;
        let mut ratios: Vec<f64> = self
            .passages
            .iter()
            .filter(|[mid, side]| mid + side > gate)
            .map(|[mid, side]| decibels(side.max(SILENCE) / mid.max(SILENCE)))
            .collect();
        (
            decibels(side / mid),
            quantile(&mut ratios, 0.95).unwrap_or_default(),
        )
    }
}
