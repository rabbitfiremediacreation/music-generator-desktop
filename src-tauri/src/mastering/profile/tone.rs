//! Average spectrum of a song: summed up in a few wide bands and as a smoothed curve.
use super::{
    super::curve::{edges, Curve, BODY},
    cutoff::cutoff,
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

pub(super) struct Tone {
    rate: f64,
    transform: Transform,
    frame: Vec<[f64; 2]>,
    spectrum: Box<Spectrum>,
    power: Vec<f64>,
    /// How far the next window begins behind the last one.
    hop: usize,
    samples: usize,
    frames: usize,
}

/// The balance of a song in which every moment counts the same, wherever its hits fall. Own curves are
/// computed from it and compared with it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(in crate::mastering) struct Even {
    /// The smoothed long-term spectrum.
    pub spectrum: Curve,
    /// How many decibels each band of the song lies above the noise of a 16-bit file, before
    /// anything is related to the body.
    pub clearance: Curve,
    /// Where the song ends in hertz: at the cutoff of a codec or at the end of its sample rate.
    pub top: f64,
}

impl Tone {
    pub fn new(rate: f64) -> Self {
        Self::with_hop(rate, SIZE)
    }

    /// Windows that overlap by three quarters, so that every sample weighs the same wherever it
    /// falls. Only the first and last 40 milliseconds weigh less: windows with silence around the
    /// song would hold a hard edge, which looks like highs that the song does not have.
    pub fn overlapping(rate: f64) -> Self {
        Self::with_hop(rate, SIZE / 4)
    }

    /// Like `overlapping`, but the first and last samples weigh the same as well. The silence before
    /// the first sample completes the windows at the start, see `mean` for the end.
    pub fn complete(rate: f64) -> Self {
        let mut tone = Self::overlapping(rate);
        tone.frame.resize(SIZE - tone.hop, [0.0; 2]);
        tone
    }

    fn with_hop(rate: f64, hop: usize) -> Self {
        Self {
            rate,
            transform: Transform::new(),
            frame: Vec::with_capacity(SIZE),
            spectrum: Box::new([[0.0; 2]; SIZE]),
            power: vec![0.0; SIZE / 2],
            hop,
            samples: 0,
            frames: 0,
        }
    }

    pub fn add(&mut self, pair: [f64; 2]) {
        self.samples += 1;
        self.frame.push(pair);
        if self.frame.len() == SIZE {
            self.add_frame();
        }
    }

    fn add_frame(&mut self) {
        self.transform.analyze_pair(&self.frame, &mut self.spectrum);
        self.frame.drain(..self.hop);
        self.frames += 1;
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

    /// Bass, warmth, presence and air compared with the body, and the smoothed long-term spectrum.
    /// A band without any signal counts as balanced, because there is nothing to correct.
    pub fn finish(self) -> ([f64; 4], Curve) {
        let body = self.level(BODY);
        let bands = BANDS.map(|band| {
            self.level(band)
                .zip(body)
                .map_or(0.0, |(level, body)| level - body)
        });
        (bands, self.curve())
    }

    /// Power per octave of the thirds of an octave within `range`, averaged over all samples. It
    /// compares with the same value measured at another sample rate.
    pub fn mean(mut self, range: (f64, f64)) -> Option<f64> {
        let samples = self.samples as f64;
        (0..SIZE).for_each(|_| self.add([0.0; 2]));
        let level = Curve::through(|center| self.density(edges(center))).level(range)?;
        Some(level - decibels(samples))
    }

    /// What own curves need to know, from overlapping windows.
    pub fn even(self) -> Even {
        let noise = self.noise();
        let nyquist = self.rate / 2.0;
        Even {
            spectrum: self.curve(),
            clearance: Curve::through(|center| {
                let (from, to) = edges(center);
                let bins = (to.min(nyquist) - from) * SIZE as f64 / self.rate;
                Some(self.density((from, to))? - decibels(noise * bins / (to / from).log2()))
            }),
            top: cutoff(nyquist, |band| self.density(band)).unwrap_or(nyquist),
        }
    }

    fn curve(&self) -> Curve {
        Curve::from_fn(|center| self.density(edges(center)))
    }

    /// The power that the noise of a 16-bit file adds to every bin of `power`. Rounding with the
    /// usual triangular dither has a variance of a quarter of a squared step. It lies evenly over
    /// all bins of both channels, weighted by the window.
    fn noise(&self) -> f64 {
        let step: f64 = 1.0 / 32_768.0;
        let window: f64 = self.transform.window.iter().map(|gain| gain * gain).sum();
        2.0 * step * step / 4.0 * window * self.frames as f64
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
