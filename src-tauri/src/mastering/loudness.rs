//! Gated loudness according to ITU-R BS.1770 for any sample rate.
use crate::signal::biquad::Biquad;
use std::f64::consts::PI;

const OFFSET: f64 = -0.691;
const ABSOLUTE_GATE: f64 = -70.0;
const HOPS_PER_BLOCK: usize = 4;

/// Collects the weighted power of every 100 ms hop.
pub(super) struct Loudness {
    weighting: [Biquad; 2],
    /// Share of the two processed sides that the file really has. Mono is processed twice.
    share: f64,
    hop: usize,
    filled: usize,
    power: f64,
    hops: Vec<f64>,
}

impl Loudness {
    pub fn new(rate: f64, channels: u16) -> Self {
        Self {
            weighting: [shelf(rate), high_pass(rate)],
            share: f64::from(channels) / 2.0,
            hop: (rate / 10.0).round() as usize,
            filled: 0,
            power: 0.0,
            hops: Vec::new(),
        }
    }

    pub fn add(&mut self, block: &[[f64; 2]]) {
        for pair in block {
            let mut pair = *pair;
            self.weighting
                .iter_mut()
                .for_each(|filter| filter.process(&mut pair));
            self.power += pair[0] * pair[0] + pair[1] * pair[1];
            self.filled += 1;
            if self.filled == self.hop {
                self.close_hop();
            }
        }
    }

    fn close_hop(&mut self) {
        self.hops.push(self.share * self.power / self.hop as f64);
        self.filled = 0;
        self.power = 0.0;
    }

    /// Integrated loudness in LUFS. Silence has none, and short audio counts as one padded block.
    pub fn integrated(&mut self) -> Option<f64> {
        if self.hops.len() < HOPS_PER_BLOCK {
            self.close_hop();
            self.hops.resize(HOPS_PER_BLOCK, 0.0);
        }
        let blocks: Vec<f64> = self.hops.windows(HOPS_PER_BLOCK).map(mean).collect();
        let audible: Vec<f64> = above(blocks, power(ABSOLUTE_GATE));
        if audible.is_empty() {
            return None;
        }
        let gate = mean(&audible) / 10.0;
        Some(level(mean(&above(audible, gate))))
    }
}

fn above(blocks: Vec<f64>, gate: f64) -> Vec<f64> {
    blocks.into_iter().filter(|power| *power > gate).collect()
}

fn mean(powers: &[f64]) -> f64 {
    powers.iter().sum::<f64>() / powers.len() as f64
}

fn level(power: f64) -> f64 {
    OFFSET + 10.0 * power.log10()
}

fn power(level: f64) -> f64 {
    10_f64.powf((level - OFFSET) / 10.0)
}

/// The head-related shelf, derived from its analog prototype.
fn shelf(rate: f64) -> Biquad {
    let k = (PI * 1_681.974_450_955_533 / rate).tan();
    let q = 0.707_175_236_955_419_6;
    let high = 10_f64.powf(3.999_843_853_973_347 / 20.0);
    let band = high.powf(0.499_666_774_154_541_6);
    let a0 = 1.0 + k / q + k * k;
    Biquad::new([
        (high + band * k / q + k * k) / a0,
        2.0 * (k * k - high) / a0,
        (high - band * k / q + k * k) / a0,
        2.0 * (k * k - 1.0) / a0,
        (1.0 - k / q + k * k) / a0,
    ])
}

fn high_pass(rate: f64) -> Biquad {
    let k = (PI * 38.135_470_876_024_44 / rate).tan();
    let q = 0.500_327_037_323_877_3;
    let a0 = 1.0 + k / q + k * k;
    Biquad::new([
        1.0,
        -2.0,
        1.0,
        2.0 * (k * k - 1.0) / a0,
        (1.0 - k / q + k * k) / a0,
    ])
}
