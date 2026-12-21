//! Average spectrum of a song: summed up in a few wide bands and as a smoothed curve.
use super::{
    super::curve::{edges, Curve, BODY},
    decibels,
};
use crate::signal::fft::{pair_power, Spectrum, Transform, SIZE};

/// Bass, warmth, presence and air.
pub(in crate::mastering) const BANDS: [(f64, f64); 4] = [
    (40.0, 120.0),
    (160.0, 500.0),
    (4_000.0, 8_000.0),
    (9_000.0, 16_000.0),
];

/// The upper end of a band is its last twenty-fourth of an octave.
const UPPER: f64 = 1.029_302_236_643_492;

pub(super) struct Tone {
    rate: f64,
    transform: Transform,
    frame: Vec<[f64; 2]>,
    spectrum: Box<Spectrum>,
    power: Vec<f64>,
}

impl Tone {
    pub fn new(rate: f64) -> Self {
        Self {
            rate,
            transform: Transform::new(),
            frame: Vec::with_capacity(SIZE),
            spectrum: Box::new([[0.0; 2]; SIZE]),
            power: vec![0.0; SIZE / 2],
        }
    }

    pub fn add(&mut self, pair: [f64; 2]) {
        self.frame.push(pair);
        if self.frame.len() == SIZE {
            self.add_frame();
        }
    }

    fn add_frame(&mut self) {
        self.transform.analyze_pair(&self.frame, &mut self.spectrum);
        self.frame.clear();
        for (bin, power) in self.power.iter_mut().enumerate() {
            *power += pair_power(&self.spectrum, bin);
        }
    }

    /// Power per octave of the part of the band that the sample rate can hold.
    fn level(&self, (from, to): (f64, f64)) -> Option<f64> {
        let to = to.min(self.rate / 2.0);
        let bin = |hertz: f64| (hertz * SIZE as f64 / self.rate) as usize;
        let sum: f64 = self.power.get(bin(from)..bin(to))?.iter().sum();
        (sum > 0.0).then(|| decibels(sum / (to / from).log2()))
    }

    /// Bass, warmth, presence and air compared with the body, the smoothed long-term spectrum and
    /// the level at the upper end of its bands.
    /// A band without any signal counts as balanced, because there is nothing to correct.
    pub fn finish(self) -> ([f64; 4], Curve, Curve) {
        let body = self.level(BODY);
        let bands = BANDS.map(|band| {
            self.level(band)
                .zip(body)
                .map_or(0.0, |(level, body)| level - body)
        });
        let spectrum = Curve::through(|center| self.density(edges(center)));
        let upper = Curve::through(|center| {
            let (_, to) = edges(center);
            let from = to / UPPER;
            (to <= self.rate / 2.0).then(|| self.density((from, to)))?
        });
        (bands, spectrum.relative(), upper.relative_to(&spectrum))
    }

    /// Power per octave between two frequencies, as far as the sample rate reaches. Each bin counts
    /// with the part of its width that lies in between, so that even the narrow bands of the bass
    /// get their share.
    fn density(&self, (from, to): (f64, f64)) -> Option<f64> {
        let width = self.rate / SIZE as f64;
        let to = to.min(self.rate / 2.0);
        let power: f64 = self
            .power
            .iter()
            .enumerate()
            .map(|(bin, power)| {
                let (low, high) = ((bin as f64 - 0.5) * width, (bin as f64 + 0.5) * width);
                power * ((high.min(to) - low.max(from)) / width).max(0.0)
            })
            .sum();
        (from < to && power > 0.0).then(|| decibels(power / (to / from).log2()))
    }
}
