//! Turns latents into rows the language model can read.

use super::pyramid::Dense;
use crate::model::weights::Weights;
use anyhow::Result;
use mlx_rs::{nn, Array, Dtype};
use std::path::Path;

pub struct Projector {
    mean: Array,
    deviation: Array,
    layers: [Dense; 3],
    /// Marks the rows the model answers at.
    answer: Array,
}

impl Projector {
    pub fn open(file: &Path) -> Result<Self> {
        let mut weights = Weights::open(file)?;
        Ok(Self {
            mean: weights.take_as("mean", Dtype::Float32)?,
            deviation: weights.take_as("std", Dtype::Float32)?,
            layers: [
                Dense::load(&mut weights, "net.0")?,
                Dense::load(&mut weights, "net.2")?,
                Dense::load(&mut weights, "net.4")?,
            ],
            answer: weights.take_as("slot", Dtype::Bfloat16)?,
        })
    }

    /// `latents` as a question and as the place of the answer, both `[1, rows, width]`.
    pub fn forward(&self, latents: &Array) -> Result<(Array, Array)> {
        let [first, second, third] = &self.layers;
        let x = (latents - &self.mean) / &self.deviation;
        let x = nn::gelu(first.forward(&x)?)?;
        let x = nn::gelu(second.forward(&x)?)?;
        let rows = third.forward(&x)?.as_dtype(Dtype::Bfloat16)?;
        let rows = rows.expand_dims(0)?;
        let answer = &rows + &self.answer;
        Ok((rows, answer))
    }
}
