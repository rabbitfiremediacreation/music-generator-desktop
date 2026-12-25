//! The plain transformer all three text and timbre encoders are built from.

use crate::model::{
    weights::{Norm, Weights},
    Attention, Mixer,
};
use anyhow::Result;
use mlx_rs::{error, Array};

struct Block {
    attention_norm: Norm,
    attention: Attention,
    mixer_norm: Norm,
    mixer: Mixer,
}

impl Block {
    fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        Ok(Self {
            attention_norm: Norm::load(weights, &format!("{name}.input_layernorm"))?,
            attention: Attention::load(weights, &format!("{name}.self_attn"))?,
            mixer_norm: Norm::load(weights, &format!("{name}.post_attention_layernorm"))?,
            mixer: Mixer::load(weights, &format!("{name}.mlp"))?,
        })
    }

    fn forward(&self, x: &Array, mask: Option<&Array>) -> error::Result<Array> {
        let read = self.attention_norm.forward(x)?;
        let x = x + self.attention.within(&read, mask, None)?;
        Ok(&x + self.mixer.forward(&self.mixer_norm.forward(&x)?)?)
    }
}

pub struct Transformer {
    blocks: Vec<Block>,
    norm: Norm,
}

impl Transformer {
    /// `prefix` stands before the names of all tensors.
    pub fn load(weights: &mut Weights, prefix: &str, depth: usize) -> Result<Self> {
        let blocks =
            (0..depth).map(|index| Block::load(weights, &format!("{prefix}layers.{index}")));
        Ok(Self {
            blocks: blocks.collect::<Result<_>>()?,
            norm: Norm::load(weights, &format!("{prefix}norm"))?,
        })
    }

    /// `mask` tells by the number of a block which tokens may read which.
    pub fn forward<'a>(
        &self,
        x: Array,
        mask: impl Fn(usize) -> Option<&'a Array>,
    ) -> error::Result<Array> {
        let mut blocks = self.blocks.iter().enumerate();
        let x = blocks.try_fold(x, |x, (index, block)| block.forward(&x, mask(index)))?;
        self.norm.forward(&x)
    }
}
