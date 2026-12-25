//! Frozen tensors of the published checkpoint.

use anyhow::{Context, Result};
use mlx_rs::{error, fast, ops, Array, Dtype};
use std::{collections::HashMap, path::Path};

const EPSILON: f32 = 1e-6;

/// Tensors of one safetensors file in the precision the model computes with. MLX reads a tensor
/// only when it is used, so the parts of the file nobody takes cost nothing.
pub struct Weights {
    tensors: HashMap<String, Array>,
    precision: Dtype,
}

impl Weights {
    pub fn open(path: &Path, precision: Dtype) -> Result<Self> {
        let tensors = Array::load_safetensors(path)
            .with_context(|| format!("Could not read {}", path.display()))?;
        Ok(Self { tensors, precision })
    }

    pub fn precision(&self) -> Dtype {
        self.precision
    }

    pub fn take(&mut self, name: &str) -> Result<Array> {
        self.take_as(name, self.precision)
    }

    pub fn take_as(&mut self, name: &str, precision: Dtype) -> Result<Array> {
        let tensor = self.tensors.remove(name);
        let tensor = tensor.with_context(|| format!("The model file lacks {name}"))?;
        Ok(tensor.as_dtype(precision)?)
    }
}

/// A linear layer with bias. It computes in FP32, because everything it feeds stays constant
/// while a step differentiates.
pub struct Projection {
    pub weight: Array,
    pub bias: Array,
}

impl Projection {
    pub fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        Ok(Self {
            weight: weights.take_as(&format!("{name}.weight"), Dtype::Float32)?,
            bias: weights.take_as(&format!("{name}.bias"), Dtype::Float32)?,
        })
    }

    pub fn forward(&self, x: &Array) -> error::Result<Array> {
        ops::addmm(&self.bias, x, self.weight.t(), None, None)
    }
}

/// RMS normalization over the last axis.
pub struct Norm(Array);

impl Norm {
    pub fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        Ok(Self(weights.take(&format!("{name}.weight"))?))
    }

    pub fn forward(&self, x: &Array) -> error::Result<Array> {
        fast::rms_norm(x, Some(&self.0), EPSILON)
    }

    pub fn array(&self) -> &Array {
        &self.0
    }
}
