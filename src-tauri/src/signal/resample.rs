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

#[cfg(test)]
mod tests {
    use super::*;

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
