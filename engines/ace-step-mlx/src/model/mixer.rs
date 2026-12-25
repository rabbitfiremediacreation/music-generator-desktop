//! The gated feed-forward network of every layer.

use super::weights::{Matrix, Weights};
use anyhow::Result;
use mlx_rs::{error, nn, Array};

pub struct Mixer {
    gate: Matrix,
    up: Matrix,
    down: Matrix,
}

impl Mixer {
    pub fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        let mut take = |part: &str| Matrix::load(weights, &format!("{name}.{part}_proj"));
        Ok(Self {
            gate: take("gate")?,
            up: take("up")?,
            down: take("down")?,
        })
    }

    pub fn forward(&self, x: &Array) -> error::Result<Array> {
        let gate = nn::silu(self.gate.forward(x)?)?;
        self.down.forward(&(gate * self.up.forward(x)?))
    }

    pub fn arrays(&self) -> [&Array; 3] {
        [&self.gate, &self.up, &self.down].map(Matrix::array)
    }
}
