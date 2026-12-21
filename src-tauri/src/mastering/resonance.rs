//! Lowers narrow parts of the spectrum while they stand out from their surroundings.
use super::{audio::Block, chain::Stage};
use crate::signal::{
    biquad::amplitude,
    fft::{pair_power, Spectrum, Transform, SIZE},
};
use std::ops::Range;

/// The filter starts a new frame every `HOP` frames, counted from the first frame it hears.
pub(super) const HOP: usize = SIZE / 4;
const BINS: usize = SIZE / 2 + 1;
/// Four overlapping squared Hann windows add up to one and a half.
const OVERLAP_GAIN: f64 = 2.0 / 3.0;
const POWER_MS: f64 = 60.0;
const ATTACK_MS: f64 = 15.0;
const RELEASE_MS: f64 = 110.0;
const SILENCE: f64 = 1e-12;

/// How far something may stand out and how strongly the rest is lowered, in decibels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Settings {
    pub tonal_threshold: f64,
    pub broad_threshold: f64,
    pub slope: f64,
    pub limit: f64,
}

impl Settings {
    /// The same thresholds with half the effect.
    pub fn halved(self) -> Self {
        Self {
            slope: self.slope / 2.0,
            limit: self.limit / 2.0,
            ..self
        }
    }
}

/// One frequency with the neighbourhoods it is compared with.
struct Probe {
    tonal: Range<usize>,
    broad: Range<usize>,
    lower: Range<usize>,
    upper: Range<usize>,
    smoothing: Range<usize>,
    tonal_guard: f64,
    broad_guard: f64,
}

pub(crate) struct Resonance {
    transform: Transform,
    settings: Settings,
    probes: Vec<Probe>,
    input: Vec<[f64; 2]>,
    output: Vec<[f64; 2]>,
    position: usize,
    spectrum: Box<Spectrum>,
    power: Vec<f64>,
    reduction: Vec<f64>,
    tracking: f64,
    attack: f64,
    release: f64,
}

impl Resonance {
    pub fn stage(settings: Option<Settings>, rate: f64) -> Option<Box<dyn Stage>> {
        settings.map(|settings| Box::new(Self::new(settings, rate)) as Box<dyn Stage>)
    }

    pub fn new(settings: Settings, rate: f64) -> Self {
        let coefficient = |ms: f64| 1.0 - (-(HOP as f64) * 1000.0 / (ms * rate)).exp();
        Self {
            transform: Transform::new(),
            settings,
            probes: (0..BINS)
                .map(|bin| Probe::new(bin, rate / SIZE as f64))
                .collect(),
            input: vec![[0.0; 2]; SIZE],
            output: vec![[0.0; 2]; SIZE],
            position: 0,
            spectrum: Box::new([[0.0; 2]; SIZE]),
            power: vec![0.0; BINS],
            reduction: vec![0.0; BINS],
            tracking: coefficient(POWER_MS),
            attack: coefficient(ATTACK_MS),
            release: coefficient(RELEASE_MS),
        }
    }

    /// Both channels share one complex transform because the mask is real and the same for both.
    fn frame(&mut self) {
        self.transform.analyze_pair(&self.input, &mut self.spectrum);
        self.track_power();
        self.track_reduction();
        self.apply_mask();
        self.transform.inverse(&mut self.spectrum);
        self.output.copy_within(HOP.., 0);
        self.output[SIZE - HOP..].fill([0.0; 2]);
        for ((sum, bin), window) in self
            .output
            .iter_mut()
            .zip(self.spectrum.iter())
            .zip(&self.transform.window)
        {
            sum[0] += bin[0] * window * OVERLAP_GAIN;
            sum[1] += bin[1] * window * OVERLAP_GAIN;
        }
        self.input.copy_within(HOP.., 0);
    }

    fn track_power(&mut self) {
        for (bin, power) in self.power.iter_mut().enumerate() {
            *power += (pair_power(&self.spectrum, bin) - *power) * self.tracking;
        }
    }

    fn track_reduction(&mut self) {
        let sums = running_sums(&self.power);
        let wanted: Vec<f64> = self
            .probes
            .iter()
            .map(|probe| probe.reduction(&sums, self.settings))
            .collect();
        let sums = running_sums(&wanted);
        for (reduction, probe) in self.reduction.iter_mut().zip(&self.probes) {
            let wanted = mean(&sums, &probe.smoothing);
            let speed = if wanted > *reduction {
                self.attack
            } else {
                self.release
            };
            *reduction += (wanted - *reduction) * speed;
        }
    }

    fn apply_mask(&mut self) {
        for (bin, reduction) in self.reduction.iter().enumerate() {
            if *reduction > 1e-3 {
                let gain = amplitude(-reduction);
                self.spectrum[bin] = self.spectrum[bin].map(|part| part * gain);
                if bin % (SIZE / 2) != 0 {
                    let mirrored = &mut self.spectrum[SIZE - bin];
                    *mirrored = mirrored.map(|part| part * gain);
                }
            }
        }
    }
}

impl Stage for Resonance {
    fn latency(&self) -> usize {
        SIZE
    }

    fn process(&mut self, block: &mut Block) {
        for pair in block {
            self.input[SIZE - HOP + self.position] = *pair;
            *pair = self.output[self.position];
            self.position += 1;
            if self.position == HOP {
                self.frame();
                self.position = 0;
            }
        }
    }
}

impl Probe {
    /// Surroundings span an octave. Low notes need more evidence than whistles and harsh highs.
    fn new(bin: usize, width: f64) -> Self {
        let around = |from: f64, to: f64| {
            let center = bin as f64;
            let start = ((center * from).round() as usize).min(BINS - 1);
            start..((center * to).round() as usize).clamp(start + 1, BINS)
        };
        let hz = bin as f64 * width;
        let octaves_below = |reference: f64| (reference / hz.max(1.0)).log2().max(0.0);
        let tonal = bin.saturating_sub(1)..(bin + 2).min(BINS);
        let reach = (bin / 24).max(1);
        Self {
            broad: around(0.89, 1.12),
            lower: around(0.6, 0.84),
            upper: around(1.19, 1.68),
            smoothing: bin.saturating_sub(reach)..(bin + reach + 1).min(BINS),
            tonal,
            tonal_guard: 9.0 * octaves_below(3_000.0),
            broad_guard: 12.0 * octaves_below(3_500.0),
        }
    }

    /// Compare with the louder side so that a falling or rising spectrum is not a resonance.
    fn reduction(&self, sums: &[f64], settings: Settings) -> f64 {
        let surroundings = mean(sums, &self.lower).max(mean(sums, &self.upper));
        if surroundings <= SILENCE {
            return 0.0;
        }
        let excess = |range: &Range<usize>, threshold: f64| {
            10.0 * (mean(sums, range) / surroundings).max(1e-12).log10() - threshold
        };
        let tonal = excess(&self.tonal, settings.tonal_threshold + self.tonal_guard);
        let broad = excess(&self.broad, settings.broad_threshold + self.broad_guard);
        (tonal.max(broad).max(0.0) * settings.slope).min(settings.limit)
    }
}

fn running_sums(values: &[f64]) -> Vec<f64> {
    let mut sums = Vec::with_capacity(values.len() + 1);
    let mut sum = 0.0;
    sums.push(sum);
    for value in values {
        sum += value;
        sums.push(sum);
    }
    sums
}

fn mean(sums: &[f64], range: &Range<usize>) -> f64 {
    (sums[range.end] - sums[range.start]) / range.len() as f64
}
