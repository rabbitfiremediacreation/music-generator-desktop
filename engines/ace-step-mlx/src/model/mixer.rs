//! The gated feed-forward network of every layer.

use super::weights::Weights;
use anyhow::Result;
use mlx_rs::{error, nn, Array};

pub struct Mixer {
    gate: Array,
    up: Array,
    down: Array,
}

impl Mixer {
    pub fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        let mut take = |part: &str| weights.take(&format!("{name}.{part}_proj.weight"));
        Ok(Self {
            gate: take("gate")?,
            up: take("up")?,
            down: take("down")?,
        })
    }

    pub fn forward(&self, x: &Array) -> error::Result<Array> {
        let gate = nn::silu(x.matmul(self.gate.t())?)?;
        (gate * x.matmul(self.up.t())?).matmul(self.down.t())
    }

    pub fn arrays(&self) -> [&Array; 3] {
        [&self.gate, &self.up, &self.down]
    }
}
