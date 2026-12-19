//! The decoder's residual blocks on MLX's own convolutions.

use super::{
    phases::{split, weave, Layout},
    Affine, STRIDES,
};
use crate::model::{
    kernel::{Call, Kernel},
    snake::Snake,
    weights::Weights,
};
use anyhow::Result;
use mlx_rs::{fast::TemplateArg, ops, transforms::eval, Array};

/// One convolution producing `time_phases * frequency_phases` interleaved outputs.
struct PhaseConvolution {
    weight: Array,
    layout: Layout,
}

impl PhaseConvolution {
    fn forward(&self, x: &Array) -> Result<Array> {
        let (time, frequency) = (self.layout.time_padding, self.layout.frequency_padding);
        if time.0 == time.1 && frequency.0 == frequency.1 {
            let padding = (time.0, frequency.0);
            return Ok(ops::conv2d(x, &self.weight, None, padding, None, None)?);
        }
        let x = ops::pad(x, &[(0, 0), time, frequency, (0, 0)], None, None)?;
        Ok(ops::conv2d(x, &self.weight, None, None, None, None)?)
    }
}

struct Block {
    stride: (i32, i32),
    act: Snake,
    conv: Affine,
    projection: Affine,
    upsample: Vec<PhaseConvolution>,
}

impl Block {
    fn load(weights: &mut Weights, name: &str, stride: (i32, i32)) -> Result<Self> {
        let transposed = Affine::load(weights, &format!("{name}.transposed_conv"))?;
        let mut projection = Affine::load(weights, &format!("{name}.projection"))?;
        projection.bias += &transposed.bias;
        let upsample = split(&transposed.weight, stride)?
            .into_iter()
            .map(|(weight, layout)| PhaseConvolution { weight, layout })
            .collect();
        let block = Self {
            stride,
            act: Snake::load(weights, &format!("{name}.act"))?,
            conv: Affine::load(weights, &format!("{name}.conv1"))?,
            projection,
            upsample,
        };
        let phases = block.upsample.iter().map(|convolution| &convolution.weight);
        let others = [
            &block.conv.weight,
            &block.conv.bias,
            &block.projection.weight,
            &block.projection.bias,
        ];
        eval(phases.chain(others))?;
        Ok(block)
    }
}

pub struct Blocks {
    blocks: Vec<Block>,
    output: Affine,
    snake: Kernel,
    interleave: Kernel,
}

impl Blocks {
    pub fn load(weights: &mut Weights) -> Result<Self> {
        Ok(Self {
            blocks: super::block_names()
                .zip(STRIDES)
                .map(|(name, stride)| Block::load(weights, &name, stride))
                .collect::<Result<_>>()?,
            output: Affine::load(weights, "output_conv")?,
            snake: Snake::kernel()?,
            interleave: Kernel::new(
                "interleave_frequency_phases",
                &["low", "high", "shortcut"],
                &["y"],
                include_str!("../../kernels/interleave.metal"),
            )?,
        })
    }

    /// Intermediate maps are evaluated one by one: they are the largest tensors of the model.
    fn block(&self, x: &Array, block: &Block) -> Result<Array> {
        let shortcut = block.projection.linear(x)?;
        let x = block.act.per_bin(x, &self.snake)?;
        eval([&shortcut, &x])?;
        let x = block.conv.convolve(&x, 1)?;
        x.eval()?;
        let x = block.act.per_bin(&x, &self.snake)?;
        x.eval()?;
        let y = match (block.stride, block.upsample.as_slice()) {
            ((1, 1), [only]) => only.forward(&x)? + shortcut,
            ((1, _), [low, high]) => {
                let (low, high) = (low.forward(&x)?, high.forward(&x)?);
                eval([&low, &high])?;
                self.interleave(&low, &high, &shortcut, block.stride.1)?
            }
            _ => {
                let groups = block
                    .upsample
                    .iter()
                    .map(|convolution| Ok((convolution.forward(&x)?, &convolution.layout)))
                    .collect::<Result<Vec<_>>>()?;
                weave(&groups, &shortcut, block.stride)?
            }
        };
        y.eval()?;
        Ok(y)
    }

    fn interleave(
        &self,
        low: &Array,
        high: &Array,
        shortcut: &Array,
        stride: i32,
    ) -> Result<Array> {
        let mut shape = shortcut.shape().to_vec();
        shape[2] *= stride;
        let size = shape.iter().product();
        self.interleave.run_one(Call {
            inputs: &[low, high, shortcut],
            template: &[
                ("SIZE", TemplateArg::Int(size)),
                ("CHANNELS", TemplateArg::Int(shape[3])),
                ("STRIDE", TemplateArg::Int(stride)),
            ],
            grid: (size, 1, 1),
            threadgroup: (256, 1, 1),
            outputs: &[(&shape, low.dtype())],
        })
    }

    /// `[1, frames, 8, channels]` to the spectrum `[2, 4 * frames, 2048, 2]`.
    pub fn spectrum(&self, x: &Array) -> Result<Array> {
        let x = self.block(x, &self.blocks[0])?;
        let mut x = super::streams(&x)?;
        for block in &self.blocks[1..] {
            x = self.block(&x, block)?;
        }
        self.output.convolve(&x, 3)
    }
}
