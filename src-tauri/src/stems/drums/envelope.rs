use crate::stems::dsp::Biquad;

pub(super) const HOP: usize = 64;
const FLOOR_DB: f32 = -120.0;

/// A band of the drum stem whose level rise marks one kind of hit.
pub(super) struct Band {
    pub center_hz: f64,
    pub q: f64,
    pub window_ms: f64,
}

/// Level of one filtered band in dBFS, one value per `HOP` frames.
pub(super) struct Envelope {
    pub db: Vec<f32>,
}

impl Envelope {
    /// Filter `mono` through a doubled band-pass and follow its RMS over `window_ms`.
    pub(super) fn measure(mono: &[f32], band: &Band, rate: u32) -> Self {
        let rate = f64::from(rate);
        let mut filters = [
            Biquad::band_pass(band.center_hz, band.q, rate),
            Biquad::band_pass(band.center_hz, band.q, rate),
        ];
        let hops = mono.len().div_ceil(HOP);
        let mut power = Vec::with_capacity(hops);
        for block in mono.chunks(HOP) {
            let mut sum = 0.0;
            for &sample in block {
                let mut pair = [f64::from(sample), 0.0];
                for filter in &mut filters {
                    filter.process(&mut pair);
                }
                sum += pair[0] * pair[0];
            }
            power.push(sum / block.len() as f64);
        }
        let width = ((band.window_ms / 1000.0 * rate / HOP as f64).round() as usize).max(1);
        Self {
            db: trailing_mean(&power, width)
                .into_iter()
                .map(|value| (10.0 * value.max(1e-12).log10()) as f32)
                .map(|db| db.max(FLOOR_DB))
                .collect(),
        }
    }

    /// The level that only the loudest `share` of hops exceed, as a per-band reference.
    pub(super) fn percentile(&self, share: f32) -> f32 {
        let mut sorted = self.db.clone();
        sorted.sort_by(f32::total_cmp);
        sorted
            .get(
                ((sorted.len() as f32 * (1.0 - share)) as usize)
                    .min(sorted.len().saturating_sub(1)),
            )
            .copied()
            .unwrap_or(FLOOR_DB)
    }

    /// Rise against the quietest hop of the preceding `lookback` hops.
    pub(super) fn rise(&self, index: usize, lookback: usize) -> (f32, usize) {
        let start = index.saturating_sub(lookback);
        let (low, at) = self.db[start..=index].iter().enumerate().fold(
            (f32::MAX, start),
            |(low, at), (offset, &db)| {
                if db < low {
                    (db, start + offset)
                } else {
                    (low, at)
                }
            },
        );
        (self.db[index] - low, at)
    }

    pub(super) fn peak(&self, range: std::ops::Range<usize>) -> f32 {
        self.db[range.start.min(self.db.len())..range.end.min(self.db.len())]
            .iter()
            .copied()
            .fold(FLOOR_DB, f32::max)
    }
}

fn trailing_mean(values: &[f64], width: usize) -> Vec<f64> {
    let mut sum = 0.0;
    values
        .iter()
        .enumerate()
        .map(|(index, value)| {
            sum += value;
            if index >= width {
                sum -= values[index - width];
            }
            sum.max(0.0) / width.min(index + 1) as f64
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f64, frames: usize) -> Vec<f32> {
        (0..frames)
            .map(|i| (std::f64::consts::TAU * hz * i as f64 / 44_100.0).sin() as f32)
            .collect()
    }

    #[test]
    fn in_band_tones_are_louder_than_out_of_band_tones() {
        let band = Band {
            center_hz: 60.0,
            q: 0.9,
            window_ms: 10.0,
        };
        let low = Envelope::measure(&tone(60.0, 44_100), &band, 44_100);
        let high = Envelope::measure(&tone(5000.0, 44_100), &band, 44_100);
        assert!(low.percentile(0.5) - high.percentile(0.5) > 40.0);
        assert!((low.percentile(0.5) + 3.0).abs() < 1.5);
    }

    #[test]
    fn rise_finds_the_quiet_start() {
        let envelope = Envelope {
            db: vec![-60.0, -61.0, -20.0, -10.0],
        };
        assert_eq!(envelope.rise(3, 3), (51.0, 1));
    }

    #[test]
    fn trailing_mean_averages_the_window() {
        assert_eq!(trailing_mean(&[2.0, 4.0, 6.0], 2), vec![2.0, 3.0, 5.0]);
    }
}
