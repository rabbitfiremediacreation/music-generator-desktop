//! The encoder of the autoencoder: 48 kHz stereo to 25 latents per second.

use super::wav::{Stereo, RATE};
use crate::model::weights::Weights;
use anyhow::Result;
use mlx_rs::{error, nn, ops, ops::indexing::IndexOp, random, transforms::eval, Array, Dtype};
use std::path::Path;

/// Samples of one latent.
const FRAME: usize = 1920;
/// Samples encoded at once, and what surrounds them on both sides so that no seam is heard.
const PIECE: usize = 6 * RATE;
const OVERLAP: usize = 2 * RATE;
const STRIDES: [i32; 5] = [2, 4, 4, 6, 10];
const DILATIONS: [i32; 3] = [1, 3, 9];
const SMALLEST_DEVIATION: f32 = 1e-4;

struct Convolution {
    /// `[outputs, length, inputs]`.
    weight: Array,
    bias: Array,
    stride: i32,
    padding: i32,
    dilation: i32,
}

impl Convolution {
    /// The file stores the direction and the length of every output's weights apart.
    fn load(weights: &mut Weights, name: &str, stride: i32, dilation: i32) -> Result<Self> {
        let length = weights.take(&format!("{name}.weight_g"))?;
        let direction = weights.take(&format!("{name}.weight_v"))?;
        let norm = direction.square()?.sum_axes(&[1, 2], true)?.sqrt()?;
        let weight = (direction * (length / norm)).transpose_axes(&[0, 2, 1])?;
        let padding = match stride {
            1 => dilation * (weight.dim(1) - 1) / 2,
            stride => (stride + 1) / 2,
        };
        Ok(Self {
            weight,
            bias: weights.take(&format!("{name}.bias"))?,
            stride,
            padding,
            dilation,
        })
    }

    fn forward(&self, x: &Array) -> error::Result<Array> {
        let (stride, padding) = (self.stride, self.padding);
        let output = ops::conv1d(x, &self.weight, stride, padding, self.dilation, None)?;
        output.add(&self.bias)
    }
}

/// A periodic activation with a learned frequency per channel.
struct Snake {
    frequency: Array,
    height: Array,
}

impl Snake {
    fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        let mut take = |part: &str| -> Result<Array> {
            let values = weights.take(&format!("{name}.{part}"))?;
            Ok(values.reshape(&[1, 1, -1])?.exp()?)
        };
        let (frequency, width) = (take("alpha")?, take("beta")?);
        let height = (width + Array::from_f32(1e-9)).reciprocal()?;
        Ok(Self { frequency, height })
    }

    fn forward(&self, x: &Array) -> error::Result<Array> {
        x.add((x * &self.frequency).sin()?.square()? * &self.height)
    }
}

/// An activation followed by a convolution.
struct Step(Snake, Convolution);

impl Step {
    fn forward(&self, x: &Array) -> error::Result<Array> {
        self.1.forward(&self.0.forward(x)?)
    }
}

/// Three residual units and a convolution that shortens the sequence.
struct Block {
    units: Vec<[Step; 2]>,
    shorten: Step,
}

impl Block {
    fn load(weights: &mut Weights, name: &str, stride: i32) -> Result<Self> {
        let units = (1..).zip(DILATIONS).map(|(number, dilation)| {
            let unit = format!("{name}.res_unit{number}");
            let mut step = |part, dilation| -> Result<Step> {
                let snake = Snake::load(weights, &format!("{unit}.snake{part}"))?;
                let convolution = format!("{unit}.conv{part}");
                Ok(Step(
                    snake,
                    Convolution::load(weights, &convolution, 1, dilation)?,
                ))
            };
            Ok([step(1, dilation)?, step(2, 1)?])
        });
        Ok(Self {
            units: units.collect::<Result<_>>()?,
            shorten: Step(
                Snake::load(weights, &format!("{name}.snake1"))?,
                Convolution::load(weights, &format!("{name}.conv1"), stride, 1)?,
            ),
        })
    }

    fn forward(&self, x: Array) -> error::Result<Array> {
        let x = self.units.iter().try_fold(x, |x, [first, second]| {
            let change = second.forward(&first.forward(&x)?)?;
            x.add(change)
        })?;
        self.shorten.forward(&x)
    }
}

pub struct Encoder {
    input: Convolution,
    blocks: Vec<Block>,
    output: Step,
}

/// The samples from `start` to `end` as `[1, samples, 2]`.
fn piece(recording: &Stereo, start: usize, end: usize) -> Array {
    let [left, right] = &recording.0;
    let pairs = left[start..end].iter().zip(&right[start..end]);
    let samples: Vec<f32> = pairs.flat_map(|(left, right)| [*left, *right]).collect();
    Array::from_slice(&samples, &[1, (end - start) as i32, 2])
}

impl Encoder {
    pub fn open(file: &Path) -> Result<Self> {
        let weights = &mut Weights::open(file, Dtype::Float32)?;
        let blocks = STRIDES.iter().enumerate();
        let blocks = blocks.map(|(index, stride)| {
            Block::load(weights, &format!("encoder.block.{index}"), *stride)
        });
        Ok(Self {
            blocks: blocks.collect::<Result<_>>()?,
            input: Convolution::load(weights, "encoder.conv1", 1, 1)?,
            output: Step(
                Snake::load(weights, "encoder.snake1")?,
                Convolution::load(weights, "encoder.conv2", 1, 1)?,
            ),
        })
    }

    /// Means and deviations of the latents, side by side.
    fn forward(&self, samples: &Array) -> error::Result<Array> {
        let x = self.input.forward(samples)?;
        let x = self
            .blocks
            .iter()
            .try_fold(x, |x, block| block.forward(x))?;
        self.output.forward(&x)
    }

    /// The part of the encoded recording that starts at `start`, computed with its surroundings.
    fn encode_piece(&self, recording: &Stereo, start: usize) -> Result<Array> {
        let length = recording.frames();
        let end = (start + PIECE).min(length);
        let before = start.saturating_sub(OVERLAP);
        let encoded = self.forward(&piece(recording, before, (end + OVERLAP).min(length)))?;
        let first = ((start - before) / FRAME) as i32;
        let count = ((end - start) / FRAME) as i32;
        let encoded = encoded.index((.., first..first + count));
        eval([&encoded])?;
        Ok(encoded)
    }

    /// One random sample of the latents, always the same one for the same recording.
    pub fn encode(&self, recording: &Stereo) -> Result<Array> {
        let pieces = (0..recording.frames()).step_by(PIECE);
        let pieces = pieces.map(|start| self.encode_piece(recording, start));
        let encoded = ops::concatenate(&pieces.collect::<Result<Vec<_>>>()?, 1)?;
        let parts = ops::split_equal(&encoded, 2, -1)?;
        let deviation = nn::softplus(&parts[1])? + Array::from_f32(SMALLEST_DEVIATION);
        let noise = random::normal::<f32>(parts[0].shape(), None, None, &random::key(0)?)?;
        Ok(&parts[0] + deviation * noise)
    }
}
