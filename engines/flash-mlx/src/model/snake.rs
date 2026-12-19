//! The Snake activation of the audio decoder.

use super::{
    kernel::{Call, Kernel},
    weights::Weights,
};
use anyhow::Result;
use mlx_rs::{fast::TemplateArg, Array, Dtype};

pub struct Snake {
    pub alpha: Array,
    pub inverse_beta: Array,
}

impl Snake {
    pub fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        Ok(Self {
            alpha: weights.take_as(&format!("{name}.alpha"), Dtype::Float16)?,
            inverse_beta: weights.take_as(&format!("{name}.inverse_beta"), Dtype::Float16)?,
        })
    }

    /// The kernel that applies one factor per frequency bin in a single pass.
    pub fn kernel() -> Result<Kernel> {
        Kernel::new(
            "snake_per_frequency",
            &["x", "alpha", "inverse_beta"],
            &["y"],
            include_str!("../kernels/snake.metal"),
        )
    }

    /// One factor per channel, for `[batch, time, channels]`.
    pub fn per_channel(&self, x: &Array) -> Result<Array> {
        Ok(x + &self.inverse_beta * (x * &self.alpha).sin()?.square()?)
    }

    /// One factor per frequency bin, for `[batch, time, frequency, channels]`.
    pub fn per_bin(&self, x: &Array, kernel: &Kernel) -> Result<Array> {
        let size = x.size() as i32;
        kernel.run_one(Call {
            inputs: &[x, &self.alpha, &self.inverse_beta],
            template: &[
                ("SIZE", TemplateArg::Int(size)),
                ("CHANNELS", TemplateArg::Int(x.dim(-1))),
                ("BINS", TemplateArg::Int(x.dim(-2))),
            ],
            grid: (size, 1, 1),
            threadgroup: (256, 1, 1),
            outputs: &[(x.shape(), x.dtype())],
        })
    }

    /// `per_bin` from MLX's own operations.
    pub fn per_bin_plain(&self, x: &Array) -> Result<Array> {
        let (alpha, inverse_beta) = (
            self.alpha.expand_dims(1)?,
            self.inverse_beta.expand_dims(1)?,
        );
        Ok(x + inverse_beta * (x * alpha).sin()?.square()?)
    }
}
