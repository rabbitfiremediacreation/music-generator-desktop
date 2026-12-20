//! The spectral audio decoder: latents at 25 Hz to stereo PCM at 48 kHz.

mod phases;
mod plain;
mod tensor;

use super::{
    kernel::{Call, Kernel},
    snake::Snake,
    tensor_conv,
    weights::Weights,
};
use anyhow::Result;
use mlx_rs::{
    fast::TemplateArg,
    fft::irfft,
    ops,
    ops::indexing::{Ellipsis, IndexOp},
    Array, Dtype,
};
use std::{f32::consts::TAU, path::Path};

pub const SAMPLES_PER_FRAME: usize = 1920;
const FFT_SIZE: i32 = 4096;
const HOP_SIZE: i32 = 480;
const CHUNK: usize = 128;
const OVERLAP: usize = 32;
const FREQUENCY_GROUPS: i32 = 8;
/// Time and frequency stride of the residual upsampling blocks; the first one is shared.
const STRIDES: [(i32, i32); 8] = [
    (1, 1),
    (2, 2),
    (2, 2),
    (1, 2),
    (1, 2),
    (1, 4),
    (1, 2),
    (1, 2),
];

struct Affine {
    weight: Array,
    bias: Array,
}

impl Affine {
    fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        Ok(Self {
            weight: weights.take_as(&format!("{name}.weight"), Dtype::Float16)?,
            bias: weights.take_as(&format!("{name}.bias"), Dtype::Float16)?,
        })
    }

    fn linear(&self, x: &Array) -> Result<Array> {
        Ok(x.matmul(self.weight.t())? + &self.bias)
    }

    fn convolve(&self, x: &Array, padding: i32) -> Result<Array> {
        Ok(ops::conv2d(x, &self.weight, None, (padding, padding), None, None)? + &self.bias)
    }
}

/// The residual blocks and the output convolution, on the kernels this machine runs fastest.
enum Blocks {
    Plain(plain::Blocks),
    Tensor(tensor::Blocks),
}

fn block_names() -> impl Iterator<Item = String> {
    let streams = (0..STRIDES.len() - 1).map(|index| format!("decoder_stream.{index}"));
    std::iter::once("pre_split_block".to_string()).chain(streams)
}

/// The halves of the channels are left and right; they share every later weight.
fn streams(x: &Array) -> Result<Array> {
    Ok(ops::concatenate(&x.split_equal(2, -1)?, 0)?)
}

pub struct Decoder {
    bottleneck: Bottleneck,
    blocks: Blocks,
    overlap_add: Kernel,
    window: Array,
}

struct Bottleneck {
    act1: Snake,
    conv1: Affine,
    act2: Snake,
    conv2: Affine,
    shortcut: Affine,
}

impl Bottleneck {
    fn forward(&self, latent: &Array) -> Result<Array> {
        let x = self.conv1.linear(&self.act1.per_channel(latent)?)?;
        Ok(self.conv2.linear(&self.act2.per_channel(&x)?)? + self.shortcut.linear(latent)?)
    }
}

/// Where a chunk starts and which of its samples belong to the song, away from its margins.
#[derive(Debug, PartialEq)]
struct Chunk {
    start: usize,
    frames: usize,
    samples: std::ops::Range<usize>,
}

/// The chunks that hold the samples from `from` on. The grid does not depend on `from`, so a
/// continued song gets the samples a decode from its start would give.
fn chunks(total: usize, from: usize) -> Vec<Chunk> {
    let mut starts: Vec<usize> = (0..)
        .step_by(CHUNK - OVERLAP)
        .take_while(|start| start + CHUNK <= total)
        .collect();
    if starts.last().is_none_or(|start| start + CHUNK != total) {
        starts.push(total.saturating_sub(CHUNK));
    }
    let margin = OVERLAP / 2 * SAMPLES_PER_FRAME;
    let mut position = from;
    starts
        .iter()
        .enumerate()
        .filter_map(|(index, &start)| {
            let frames = CHUNK.min(total - start);
            let origin = start * SAMPLES_PER_FRAME;
            let tail = if index + 1 < starts.len() { margin } else { 0 };
            let end = frames * SAMPLES_PER_FRAME - tail;
            if origin + end <= position {
                return None;
            }
            let samples = position - origin..end;
            position = origin + end;
            Some(Chunk {
                start,
                frames,
                samples,
            })
        })
        .collect()
}

impl Decoder {
    pub fn open(directory: &Path) -> Result<Self> {
        let weights = &mut Weights::open(&directory.join("weights.safetensors"))?;
        let bottleneck = Bottleneck {
            act1: Snake::load(weights, "bottleneck_block.act")?,
            conv1: Affine::load(weights, "bottleneck_block.conv1")?,
            act2: Snake::load(weights, "bottleneck_block.act2")?,
            conv2: Affine::load(weights, "bottleneck_block.conv2")?,
            shortcut: Affine::load(weights, "bottleneck_block.shortcut")?,
        };
        let blocks = match tensor_conv::available() {
            true => Blocks::Tensor(tensor::Blocks::load(weights)?),
            false => Blocks::Plain(plain::Blocks::load(weights)?),
        };
        let phase =
            Array::arange::<_, f32>(None, FFT_SIZE, None)? * Array::from_f32(TAU / FFT_SIZE as f32);
        Ok(Self {
            bottleneck,
            blocks,
            overlap_add: Kernel::new(
                "decoder_istft_overlap_add",
                &["frames", "window"],
                &["audio"],
                include_str!("../kernels/overlap_add.metal"),
            )?,
            window: Array::from_f32(0.5) - phase.cos()? * Array::from_f32(0.5),
        })
    }

    /// `[frames, 128]` to `[2, 4 * frames, 2048, 2]`: real and imaginary bins, left channel first.
    fn spectrum(&self, latent: &Array) -> Result<Array> {
        let x = self.bottleneck.forward(&latent.expand_dims(0)?)?;
        let x = x
            .reshape(&[1, latent.dim(0), -1, FREQUENCY_GROUPS])?
            .transpose_axes(&[0, 1, 3, 2])?;
        match &self.blocks {
            Blocks::Plain(blocks) => blocks.spectrum(&x),
            Blocks::Tensor(blocks) => blocks.spectrum(&x),
        }
    }

    fn pcm(&self, latent: &Array) -> Result<Array> {
        let spectrum = self
            .spectrum(&latent.as_dtype(Dtype::Float16)?)?
            .as_dtype(Dtype::Float32)?;
        let imaginary = Array::from_complex(mlx_rs::complex64::new(0.0, 1.0));
        let bins = spectrum.index((Ellipsis, 0)) + spectrum.index((Ellipsis, 1)) * imaginary;
        // The model does not predict the Nyquist bin.
        let bins = ops::pad(bins, &[(0, 0), (0, 0), (0, 1)], None, None)?;
        let frames = irfft(bins, FFT_SIZE, -1)?;
        let samples = latent.dim(0) * SAMPLES_PER_FRAME as i32;
        self.overlap_add.run_one(Call {
            inputs: &[&frames, &self.window],
            template: &[
                ("CHANNELS", TemplateArg::Int(2)),
                ("SAMPLES", TemplateArg::Int(samples)),
                ("FRAMES", TemplateArg::Int(frames.dim(1))),
                ("FFT_SIZE", TemplateArg::Int(FFT_SIZE)),
                ("HOP_SIZE", TemplateArg::Int(HOP_SIZE)),
            ],
            grid: (2 * samples, 1, 1),
            threadgroup: (256, 1, 1),
            outputs: &[(&[2, samples], Dtype::Float32)],
        })
    }

    /// Decode latents in overlapping chunks and return interleaved stereo samples, starting
    /// with sample `from` of these latents. `progress` is called after each chunk and ends the
    /// decoding with an error.
    pub fn decode(
        &self,
        latent: &Array,
        from: usize,
        mut progress: impl FnMut() -> Result<()>,
    ) -> Result<Vec<f32>> {
        let total = latent.dim(0) as usize;
        let plan = chunks(total, from);
        let mut song = Vec::with_capacity((total * SAMPLES_PER_FRAME - from) * 2);
        for chunk in &plan {
            let rows = chunk.start as i32..(chunk.start + chunk.frames) as i32;
            let audio = self.pcm(&latent.index(rows))?;
            let kept = audio.index((.., chunk.samples.start as i32..chunk.samples.end as i32));
            let kept = kept.t().contiguous()?;
            kept.eval()?;
            song.extend_from_slice(kept.as_slice::<f32>());
            progress()?;
        }
        Ok(song)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_cover_every_sample_once() {
        for total in [1, 31, 127, 128, 129, 224, 225, 1853, 15_000] {
            let mut position = 0;
            for chunk in chunks(total, 0) {
                assert_eq!(
                    chunk.start * SAMPLES_PER_FRAME + chunk.samples.start,
                    position
                );
                assert!(chunk.samples.end <= chunk.frames * SAMPLES_PER_FRAME);
                position = chunk.start * SAMPLES_PER_FRAME + chunk.samples.end;
            }
            assert_eq!(position, total * SAMPLES_PER_FRAME);
        }
    }

    #[test]
    fn a_continued_decode_keeps_the_grid_and_skips_what_is_done() {
        let from = 300 * SAMPLES_PER_FRAME + 7;
        let (all, rest) = (chunks(768, 0), chunks(768, from));
        let first = &rest[0];
        assert_eq!(first.start * SAMPLES_PER_FRAME + first.samples.start, from);
        let skipped = all.len() - rest.len();
        assert!(skipped > 0 && all[skipped].start == first.start);
        assert_eq!(&all[skipped + 1..], &rest[1..]);
        assert!(chunks(768, 768 * SAMPLES_PER_FRAME).is_empty());
    }
}
