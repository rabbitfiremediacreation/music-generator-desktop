//! The decoder's residual blocks on the tensor matmul kernels of M5-class GPUs. Same result
//! as the blocks in `plain.rs`, as far as FP16 rounding goes.

use super::{
    phases::{split, weave, Layout},
    Affine, STRIDES,
};
use crate::model::{
    kernel::Kernel,
    snake::Snake,
    tensor_conv::{Epilogue, NarrowTensorConv, TensorConv},
    weights::Weights,
};
use anyhow::Result;
use mlx_rs::{transforms::eval, Array};

enum Upsample {
    /// All phases in one kernel, written interleaved with the shortcut added.
    Merged(TensorConv),
    Phases(Vec<(TensorConv, Layout)>),
}

struct Block {
    stride: (i32, i32),
    act: Snake,
    /// The 1x1 shortcut projection, with the transposed convolution's bias folded in.
    projection: TensorConv,
    /// Stores its result with the bias and the following Snake applied.
    conv: TensorConv,
    upsample: Upsample,
}

impl Block {
    fn load(weights: &mut Weights, name: &str, stride: (i32, i32)) -> Result<Self> {
        let transposed = Affine::load(weights, &format!("{name}.transposed_conv"))?;
        let projection = Affine::load(weights, &format!("{name}.projection"))?;
        let conv = Affine::load(weights, &format!("{name}.conv1"))?;
        let pointwise = projection.weight.expand_dims_axes(&[1, 2])?;
        let groups = split(&transposed.weight, stride)?;
        let upsample = match stride.0 {
            1 => {
                let groups: Vec<_> = groups
                    .iter()
                    .map(|(weight, layout)| (weight, layout.low()))
                    .collect();
                Upsample::Merged(TensorConv::new(&groups, None)?)
            }
            _ => Upsample::Phases(
                groups
                    .into_iter()
                    .map(|(weight, layout)| {
                        Ok((TensorConv::new(&[(&weight, layout.low())], None)?, layout))
                    })
                    .collect::<Result<_>>()?,
            ),
        };
        Ok(Self {
            stride,
            act: Snake::load(weights, &format!("{name}.act"))?,
            projection: TensorConv::new(
                &[(&pointwise, (0, 0))],
                Some(projection.bias + transposed.bias),
            )?,
            conv: TensorConv::new(&[(&conv.weight, (1, 1))], Some(conv.bias))?,
            upsample,
        })
    }

    /// `activated` is `x` after this block's Snake when the previous block already computed
    /// it. Returns the output and, where the upsampling kernel can, the output after the
    /// Snake of the block that follows.
    fn forward(
        &self,
        x: &Array,
        activated: Option<Array>,
        next: Option<&Snake>,
        snake: &Kernel,
    ) -> Result<(Array, Option<Array>)> {
        let shortcut = self.projection.forward_one(x, &Epilogue::default())?;
        let activated = match activated {
            Some(activated) => activated,
            None => self.act.per_bin(x, snake)?,
        };
        let epilogue = Epilogue {
            snake: Some(&self.act),
            ..Default::default()
        };
        let y = self.conv.forward_one(&activated, &epilogue)?;
        match &self.upsample {
            Upsample::Merged(layer) => {
                // `[.., frequency, phase * channels]` is the interleaved map.
                let shape = [
                    x.dim(0),
                    x.dim(1),
                    x.dim(2) * self.stride.1,
                    shortcut.dim(-1),
                ];
                let epilogue = Epilogue {
                    shortcut: Some(&shortcut),
                    snake_next: next,
                    ..Default::default()
                };
                let mut outputs = layer
                    .forward(&y, &epilogue)?
                    .into_iter()
                    .map(|output| output.reshape(&shape));
                let y = outputs.next().transpose()?;
                Ok((
                    y.expect("a convolution has an output"),
                    outputs.next().transpose()?,
                ))
            }
            Upsample::Phases(groups) => {
                let groups = groups
                    .iter()
                    .map(|(layer, layout)| {
                        Ok((layer.forward_one(&y, &Epilogue::default())?, layout))
                    })
                    .collect::<Result<Vec<_>>>()?;
                Ok((weave(&groups, &shortcut, self.stride)?, None))
            }
        }
    }
}

pub struct Blocks {
    blocks: Vec<Block>,
    output: NarrowTensorConv,
    snake: Kernel,
}

impl Blocks {
    pub fn load(weights: &mut Weights) -> Result<Self> {
        let blocks = super::block_names()
            .zip(STRIDES)
            .map(|(name, stride)| Block::load(weights, &name, stride))
            .collect::<Result<_>>()?;
        let output = Affine::load(weights, "output_conv")?;
        Ok(Self {
            blocks,
            output: NarrowTensorConv::new(output.weight, output.bias, (3, 3))?,
            snake: Snake::kernel()?,
        })
    }

    fn next(&self, index: usize) -> Option<&Snake> {
        self.blocks.get(index + 1).map(|block| &block.act)
    }

    /// `[1, frames, 8, channels]` to the spectrum `[2, 4 * frames, 2048, 2]`. Every block is
    /// evaluated at its boundary, so that its intermediates are released.
    pub fn spectrum(&self, x: &Array) -> Result<Array> {
        let (x, activated) = self.blocks[0].forward(x, None, self.next(0), &self.snake)?;
        eval(std::iter::once(&x).chain(&activated))?;
        let mut x = super::streams(&x)?;
        let mut activated = activated.as_ref().map(super::streams).transpose()?;
        for (index, block) in self.blocks.iter().enumerate().skip(1) {
            (x, activated) = block.forward(&x, activated, self.next(index), &self.snake)?;
            eval(std::iter::once(&x).chain(&activated))?;
        }
        self.output.forward(&x)
    }
}
