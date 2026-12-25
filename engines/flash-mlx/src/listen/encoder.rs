//! From a recording to the latents Flash's own decoder reads, 25 rows per second.
//!
//! Follows the one-pass mode of AceSpecEncoderV2 by romananderson (Apache-2.0), revision
//! `489cf0671de7b5d0bf0d070ae833e470e87baee7` of `romananderson/ACE-Music-V1-Flash-utils`.

use super::{
    limiter::limit,
    phrase::{Phrase, EPS},
    pyramid::{Dense, Pyramid},
    spectrum::planes,
};
use crate::model::{
    dit::LATENT_WIDTH,
    weights::{Norm, Weights},
};
use anyhow::Result;
use mlx_rs::{ops, transforms::eval, Array, Dtype};
use std::path::Path;
use training_kit::wav::Stereo;

const SAMPLES_PER_ROW: usize = 1920;
/// Rows the encoder hears at once, and how many of them it hears again in the next window.
const WINDOW: usize = 128;
const OVERLAP: usize = 32;
const PHRASES: usize = 6;
/// Window size and strides over time and frequency of the two pyramids.
const FINE: (i32, &str) = (4096, "4096");
const FINE_STRIDES: [(i32, i32); 7] = [(1, 2), (1, 2), (1, 4), (1, 2), (1, 2), (2, 2), (2, 2)];
const FAST: (i32, &str) = (960, "960");
const FAST_STRIDES: [(i32, i32); 7] = [(1, 2), (1, 2), (1, 3), (1, 2), (1, 2), (2, 2), (2, 1)];

pub struct Encoder {
    fine: Pyramid,
    fast: Pyramid,
    phrases: Vec<Phrase>,
    norm: Norm,
    out: Dense,
}

/// Where the windows of `rows` rows start. The last one ends with the recording.
fn starts(rows: usize) -> Vec<usize> {
    let last = rows.saturating_sub(WINDOW);
    let regular = (0..last).step_by(WINDOW - OVERLAP);
    regular.chain([last]).collect()
}

/// How much row `index` of a window counts where another window heard it as well.
fn share(index: usize, start: usize, rows: usize) -> f32 {
    let ramp = |distance: usize| ((distance + 1) as f32 / (OVERLAP + 1) as f32).min(1.0);
    let in_front = if start == 0 { 1.0 } else { ramp(index) };
    let last = start + WINDOW >= rows;
    let behind = if last { 1.0 } else { ramp(WINDOW - 1 - index) };
    in_front.min(behind)
}

impl Encoder {
    pub fn open(file: &Path) -> Result<Self> {
        let mut weights = Weights::open(file)?;
        let encoder = Self {
            fine: Pyramid::load(&mut weights, FINE.1, &FINE_STRIDES)?,
            fast: Pyramid::load(&mut weights, FAST.1, &FAST_STRIDES)?,
            phrases: (0..PHRASES)
                .map(|index| Phrase::load(&mut weights, &format!("seq_blocks.{index}")))
                .collect::<Result<_>>()?,
            norm: Norm::new(weights.take_as("z0_norm.weight", Dtype::Float32)?, EPS),
            out: Dense::load(&mut weights, "z0_head")?,
        };
        Ok(encoder)
    }

    /// Latents of one window, `[rows, LATENT_WIDTH]`.
    fn window(&self, recording: &Stereo) -> Result<Array> {
        let fine = self.fine.forward(&planes(recording, FINE.0)?)?;
        let fast = self.fast.forward(&planes(recording, FAST.0)?)?;
        let mut rows = ops::concatenate(&[fine, fast], -1)?;
        for phrase in &self.phrases {
            rows = phrase.forward(&rows)?;
        }
        Ok(self
            .out
            .forward(&self.norm.forward(&rows)?)?
            .squeeze_axes(&[0])?)
    }

    /// Latents of a whole recording. The last row is filled up with silence.
    pub fn encode(&self, recording: Stereo) -> Result<Array> {
        let mut recording = limit(recording);
        let rows = recording.0[0].len().div_ceil(SAMPLES_PER_ROW);
        for channel in &mut recording.0 {
            channel.resize(rows * SAMPLES_PER_ROW, 0.0);
        }
        let width = LATENT_WIDTH as usize;
        let mut sums = vec![0.0_f32; rows * width];
        let mut shares = vec![0.0_f32; rows];
        for start in starts(rows) {
            let samples = start * SAMPLES_PER_ROW..rows.min(start + WINDOW) * SAMPLES_PER_ROW;
            let part = recording.0.each_ref().map(|x| x[samples.clone()].to_vec());
            let latents = self.window(&Stereo(part))?.contiguous()?;
            eval([&latents])?;
            for (index, row) in latents.as_slice::<f32>().chunks(width).enumerate() {
                let share = share(index, start, rows);
                shares[start + index] += share;
                let sums = &mut sums[(start + index) * width..][..width];
                sums.iter_mut()
                    .zip(row)
                    .for_each(|(sum, x)| *sum += share * x);
            }
        }
        for (sums, share) in sums.chunks_mut(width).zip(&shares) {
            sums.iter_mut().for_each(|sum| *sum /= share);
        }
        mlx_rs::memory::clear_cache()?;
        Ok(Array::from_slice(&sums, &[rows as i32, LATENT_WIDTH]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_cover_a_recording_and_fade_only_where_they_meet() {
        assert_eq!(starts(100), [0]);
        assert_eq!(starts(128), [0]);
        assert_eq!(starts(130), [0, 2]);
        assert_eq!(starts(320), [0, 96, 192]);
        assert_eq!((share(0, 0, 320), share(127, 192, 320)), (1.0, 1.0));
        assert_eq!((share(0, 96, 320), share(64, 96, 320)), (1.0 / 33.0, 1.0));
        assert_eq!(share(127, 96, 320), 1.0 / 33.0);
    }
}
