//! Lowers low notes that keep booming far above their surroundings.
use super::{audio::Block, chain::Stage, resonance::Settings};
use crate::signal::biquad::{amplitude, Biquad};

#[cfg(test)]
mod tests;

/// The bands lie a third of an octave apart. The outer ones are only there for comparison.
const LOWEST_HZ: f64 = 40.0;
const BANDS: usize = 15;
const REACH: usize = 3;
const SHARPNESS: f64 = 4.3;
const HOP: usize = 256;
const POWER_MS: f64 = 200.0;
const MOVE_MS: f64 = 80.0;
/// Kick and bass carry a song below this frequency, so a note there has to stand out further.
const FOUNDATION_HZ: f64 = 200.0;
const FOUNDATION_GUARD: f64 = 3.0;
const SILENCE: f64 = 1e-12;

struct Band {
    filter: Biquad,
    threshold: f64,
    power: f64,
    share: f64,
    wanted: f64,
}

pub(super) struct Booming {
    bands: [Band; BANDS],
    settings: Settings,
    tracking: f64,
    moving: f64,
}

impl Booming {
    pub fn stage(settings: Option<Settings>, rate: f64) -> Option<Box<dyn Stage>> {
        settings.map(|settings| Box::new(Self::new(settings, rate)) as Box<dyn Stage>)
    }

    fn new(settings: Settings, rate: f64) -> Self {
        let coefficient = |frames: f64, ms: f64| 1.0 - (-frames * 1000.0 / (ms * rate)).exp();
        Self {
            bands: std::array::from_fn(|index| {
                let hz = LOWEST_HZ * 2_f64.powf(index as f64 / 3.0);
                let guard = FOUNDATION_GUARD * (FOUNDATION_HZ / hz).log2().max(0.0);
                Band::new(hz, settings.broad_threshold + guard, rate)
            }),
            settings,
            tracking: coefficient(HOP as f64, POWER_MS),
            moving: coefficient(1.0, MOVE_MS),
        }
    }

    /// Compare with the louder side. The octave above belongs to it, so full tones stay untouched.
    fn decide(&mut self) {
        let power = self.bands.each_ref().map(|band| band.power);
        for index in REACH..BANDS - REACH {
            let lower = (power[index - 3] + power[index - 2]) / 2.0;
            let upper = (power[index + 3] + power[index + 2]) / 2.0;
            let surroundings = lower.max(upper).max(SILENCE);
            let excess = 10.0 * (power[index] / surroundings).max(SILENCE).log10();
            self.bands[index].lower_by(excess, self.settings);
        }
    }
}

impl Stage for Booming {
    fn process(&mut self, block: &mut Block) {
        for frames in block.chunks_mut(HOP) {
            for band in &mut self.bands {
                band.process(frames, self.tracking, self.moving);
            }
            self.decide();
        }
    }
}

impl Band {
    fn new(hz: f64, threshold: f64, rate: f64) -> Self {
        Self {
            filter: Biquad::band_pass(hz, SHARPNESS, rate),
            threshold,
            power: 0.0,
            share: 0.0,
            wanted: 0.0,
        }
    }

    /// Turn the distance to the surroundings into the share of this band to take away.
    fn lower_by(&mut self, excess: f64, settings: Settings) {
        let reduction = (excess - self.threshold).max(0.0) * settings.slope;
        self.wanted = 1.0 - amplitude(-reduction.min(settings.limit));
    }

    /// Measure the band and subtract the wanted share of it, in phase with the song.
    fn process(&mut self, frames: &mut [[f64; 2]], tracking: f64, moving: f64) {
        let mut energy = 0.0;
        for pair in frames.iter_mut() {
            let mut part = *pair;
            self.filter.process(&mut part);
            energy += part[0] * part[0] + part[1] * part[1];
            self.share += (self.wanted - self.share) * moving;
            pair[0] -= part[0] * self.share;
            pair[1] -= part[1] * self.share;
        }
        self.power += (energy / frames.len() as f64 - self.power) * tracking;
    }
}
