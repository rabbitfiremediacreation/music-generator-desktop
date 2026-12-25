//! The layers that let every row of the encoder hear the seconds around it.

use super::pyramid::Dense;
use crate::model::weights::{Linear, Norm, Weights};
use anyhow::Result;
use mlx_rs::{fast, nn, ops, Array, Dtype};

const WIDTH: i32 = 768;
const HEADS: i32 = 12;
const HEAD: i32 = WIDTH / HEADS;
const REACH: i32 = 3;
const ROPE_THETA: f32 = 10_000.0;
pub const EPS: f32 = 1e-6;

/// One branch that is added to the rows: its norm and how much of it counts.
struct Branch {
    norm: Norm,
    amount: Array,
}

impl Branch {
    fn load(weights: &mut Weights, norm: &str, amount: &str) -> Result<Self> {
        Ok(Self {
            norm: Norm::new(weights.take_as(norm, Dtype::Float32)?, EPS),
            amount: weights.take_as(amount, Dtype::Float32)?,
        })
    }

    fn add(&self, x: &Array, change: impl FnOnce(&Array) -> Result<Array>) -> Result<Array> {
        Ok(x + change(&self.norm.forward(x)?)? * &self.amount)
    }
}

pub struct Phrase {
    near: Branch,
    convolution: Array,
    offset: Array,
    widen: Dense,
    narrow: Dense,
    far: Branch,
    qkv: Linear,
    mixed: Linear,
    own: Branch,
    gates: Linear,
    out: Linear,
}

impl Phrase {
    pub fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        let name = |part: &str| format!("{name}.{part}");
        let mut branch = |norm: &str, amount: &str| {
            Branch::load(weights, &name(&format!("{norm}.weight")), &name(amount))
        };
        let (near, far, own) = (
            branch("dw_norm", "gamma_conv")?,
            branch("attn_norm", "gamma_attn")?,
            branch("ffn_norm", "gamma_ffn")?,
        );
        let convolution = weights.take_as(&name("dw_conv.weight"), Dtype::Float32)?;
        let mut linear = |part: &str| -> Result<Linear> {
            let weight = weights.take_as(&name(&format!("{part}.weight")), Dtype::Float32)?;
            Ok(Linear::Full(weight))
        };
        let (qkv, mixed, gates, out) = (
            linear("qkv")?,
            linear("o_proj")?,
            linear("w12")?,
            linear("w3")?,
        );
        Ok(Self {
            near,
            convolution: convolution.swap_axes(1, 2)?,
            offset: weights.take_as(&name("dw_conv.bias"), Dtype::Float32)?,
            widen: Dense::load(weights, &name("dw_pw1"))?,
            narrow: Dense::load(weights, &name("dw_pw2"))?,
            far,
            qkv,
            mixed,
            own,
            gates,
            out,
        })
    }

    fn convolve(&self, x: &Array) -> Result<Array> {
        let x = ops::conv1d(x, &self.convolution, 1, REACH, 1, WIDTH)? + &self.offset;
        self.narrow.forward(&nn::silu(self.widen.forward(&x)?)?)
    }

    fn attend(&self, x: &Array) -> Result<Array> {
        let time = x.dim(1);
        let parts = self.qkv.forward(x)?.reshape(&[1, time, 3, HEADS, HEAD])?;
        let parts = parts.transpose_axes(&[2, 0, 3, 1, 4])?.split_equal(3, 0)?;
        let part = |index: usize| parts[index].squeeze_axes(&[0]);
        let rotate = |x: Array| fast::rope(x, HEAD, false, ROPE_THETA, 1.0, 0, None);
        let scale = (HEAD as f32).powf(-0.5);
        let (query, key) = (rotate(part(0)?)?, rotate(part(1)?)?);
        let mixed = fast::scaled_dot_product_attention(query, key, part(2)?, scale, None, None)?;
        let mixed = mixed.transpose_axes(&[0, 2, 1, 3])?;
        self.mixed.forward(&mixed.reshape(&[1, time, WIDTH])?)
    }

    fn feed_forward(&self, x: &Array) -> Result<Array> {
        let gates = self.gates.forward(x)?.split_equal(2, -1)?;
        self.out.forward(&(nn::silu(&gates[0])? * &gates[1]))
    }

    pub fn forward(&self, x: &Array) -> Result<Array> {
        let x = self.near.add(x, |x| self.convolve(x))?;
        let x = self.far.add(&x, |x| self.attend(x))?;
        self.own.add(&x, |x| self.feed_forward(x))
    }
}
