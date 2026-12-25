//! Zero-delay rational resampling of stereo audio.

pub(crate) const RADIUS: i64 = 24;

/// Window the low-pass sinc and cache each rational resampling phase.
pub(crate) struct Kernel {
    phases: Vec<[f32; (RADIUS * 2) as usize]>,
    divisor: u32,
}

impl Kernel {
    pub(crate) fn new(source_rate: u32, rate: u32) -> Self {
        let mut divisor = source_rate;
        let mut modulo = rate;
        while modulo != 0 {
            (divisor, modulo) = (modulo, divisor % modulo);
        }
        let phase_count = rate / divisor;
        let cutoff = (f64::from(rate) / f64::from(source_rate)).min(1.0) * 0.95;
        let phases = (0..phase_count)
            .map(|phase| {
                let fraction = f64::from(phase) / f64::from(phase_count);
                let mut taps = std::array::from_fn(|index| {
                    let delta = (index as i64 - RADIUS + 1) as f64 - fraction;
                    let angle = std::f64::consts::PI * delta;
                    let window = 0.5 + 0.5 * (angle / RADIUS as f64).cos();
                    let sinc = if delta.abs() < f64::EPSILON {
                        cutoff
                    } else {
                        (angle * cutoff).sin() / angle
                    };
                    (sinc * window) as f32
                });
                let total: f32 = taps.iter().sum();
                taps.iter_mut().for_each(|tap| *tap /= total);
                taps
            })
            .collect();
        Self { phases, divisor }
    }

    pub(crate) fn frame(&self, samples: &[[f32; 2]], center: u64, fraction: u32) -> [f32; 2] {
        let taps = &self.phases[(fraction / self.divisor) as usize];
        let mut summed = [0.0; 2];
        for (index, gain) in taps.iter().enumerate() {
            let input = (center as i64 + index as i64 - RADIUS + 1)
                .clamp(0, samples.len() as i64 - 1) as usize;
            summed[0] += samples[input][0] * gain;
            summed[1] += samples[input][1] * gain;
        }
        summed
    }
}

/// Convert a whole passage to another rate. Beyond its ends the first and last frame count on.
pub(crate) fn resample(samples: Vec<[f32; 2]>, source_rate: u32, rate: u32) -> Vec<[f32; 2]> {
    if source_rate == rate || samples.is_empty() {
        return samples;
    }
    let (from, to) = (u64::from(source_rate), u64::from(rate));
    let kernel = Kernel::new(source_rate, rate);
    (0..(samples.len() as u64 * to + from / 2) / from)
        .map(|frame| {
            let time = frame * from;
            kernel.frame(&samples, time / to, (time % to) as u32)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(frequency: f64, rate: u32) -> Vec<[f32; 2]> {
        (0..rate)
            .map(|frame| {
                let turn = f64::from(frame) * frequency / f64::from(rate);
                [(turn * std::f64::consts::TAU).sin() as f32; 2]
            })
            .collect()
    }

    fn loudest(samples: &[[f32; 2]]) -> f32 {
        let inner = &samples[samples.len() / 4..samples.len() * 3 / 4];
        inner.iter().fold(0.0, |peak, pair| peak.max(pair[0].abs()))
    }

    #[test]
    fn a_lower_rate_keeps_music_and_removes_what_it_cannot_hold() {
        let kept = resample(tone(1_000.0, 96_000), 96_000, 44_100);
        assert_eq!(kept.len(), 44_100);
        assert!((loudest(&kept) - 1.0).abs() < 0.01);
        assert!(loudest(&resample(tone(30_000.0, 96_000), 96_000, 44_100)) < 0.01);
    }

    #[test]
    fn the_same_rate_changes_nothing() {
        let samples = tone(440.0, 8_000);
        assert_eq!(resample(samples.clone(), 8_000, 8_000), samples);
    }

    #[test]
    fn every_phase_preserves_dc() {
        let kernel = Kernel::new(44_100, 48_000);
        for phase in 0..160 {
            let frame = kernel.frame(&[[0.5, 0.125]; 64], 32, phase * kernel.divisor);
            assert!((frame[0] - 0.5).abs() < 1e-6);
            assert!((frame[1] - 0.125).abs() < 1e-6);
        }
    }
}
