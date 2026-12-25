//! The two spectrograms the encoder reads, as `[1, time, frequency, planes]`.

use anyhow::Result;
use mlx_rs::{fft::rfft, ops, ops::indexing::IndexOp, Array, Dtype};
use std::f32::consts::{FRAC_1_SQRT_2, TAU};
use training_kit::wav::Stereo;

/// Samples between two columns.
const HOP: i32 = 480;

/// Real and imaginary part of one channel, `[time, frequency]` without the highest band.
struct Complex(Array, Array);

impl Complex {
    fn of(samples: &[f32], size: i32) -> Result<Self> {
        let window: Vec<f32> = (0..size)
            .map(|index| 0.5 - 0.5 * (TAU * index as f32 / size as f32).cos())
            .collect();
        let samples = Array::from_slice(samples, &[samples.len() as i32]);
        let padding = (size / 2, size / 2 - HOP / 2);
        let samples = ops::pad(&samples, padding, None, None)?;
        let columns = (samples.dim(0) - size) / HOP + 1;
        let columns = samples.as_strided(&[columns, size][..], &[i64::from(HOP), 1][..], 0)?;
        let bands = rfft(columns * Array::from_slice(&window, &[size]), None, None)?;
        let bands = bands.index((.., ..size / 2));
        Ok(Self(bands.real()?, bands.imag()?))
    }

    fn mixed(&self, other: &Self, sign: f32) -> Self {
        let mix =
            |a: &Array, b: &Array| (a + b * Array::from_f32(sign)) * Array::from_f32(FRAC_1_SQRT_2);
        Self(mix(&self.0, &other.0), mix(&self.1, &other.1))
    }

    fn loudness(&self) -> Result<Array> {
        let power = self.0.square()? + self.1.square()? + Array::from_f32(1e-8);
        Ok((power.sqrt()? + Array::from_f32(1e-4)).log()? * Array::from_f32(0.2))
    }
}

/// Left, right, their sum and difference, and how loud these two are, from windows of `size`.
pub fn planes(recording: &Stereo, size: i32) -> Result<Array> {
    let left = Complex::of(&recording.0[0], size)?;
    let right = Complex::of(&recording.0[1], size)?;
    let (middle, side) = (left.mixed(&right, 1.0), left.mixed(&right, -1.0));
    let loudness = [middle.loudness()?, side.loudness()?];
    let parts = [&left, &right, &middle, &side].into_iter();
    let planes: Vec<&Array> = parts
        .flat_map(|part| [&part.0, &part.1])
        .chain(&loudness)
        .collect();
    let planes = ops::stack(&planes, -1)?;
    Ok(planes.expand_dims(0)?.as_dtype(Dtype::Float32)?)
}
