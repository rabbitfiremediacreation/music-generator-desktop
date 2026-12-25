//! The latents of silence, which the decoder reads where no music is given.

use anyhow::{ensure, Context, Result};
use mlx_rs::{ops::indexing::IndexOp, Array};
use std::path::Path;

/// Where the numbers start in the published PyTorch file. The checksum of that file is pinned, so
/// they cannot move.
const START: usize = 448;
const WIDTH: i32 = 64;
/// Ten minutes, the longest recording.
const FRAMES: i32 = 15_000;

/// `[1, 15000, 64]` in FP32.
pub struct Silence(Array);

impl Silence {
    pub fn open(file: &Path) -> Result<Self> {
        let bytes = std::fs::read(file)?;
        let numbers = bytes.get(START..START + (4 * WIDTH * FRAMES) as usize);
        let numbers = numbers.context("The file of the silence is incomplete")?;
        let numbers = numbers.as_chunks().0.iter().copied();
        let numbers: Vec<f32> = numbers.map(f32::from_le_bytes).collect();
        let latents = Array::from_slice(&numbers, &[1, WIDTH, FRAMES]);
        Ok(Self(latents.transpose_axes(&[0, 2, 1])?))
    }

    /// The first `length` frames.
    pub fn frames(&self, length: i32) -> Result<Array> {
        ensure!(length <= FRAMES, "The recording is too long");
        Ok(self.0.index((.., ..length)))
    }
}
