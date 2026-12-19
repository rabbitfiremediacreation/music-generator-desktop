use anyhow::{Context, Result};
use mlx_rs::{
    fast, ops,
    ops::{indexing::IndexOp, QuantizedMatmulOptions},
    Array, Dtype,
};
use std::{collections::HashMap, path::Path};

const GROUP_SIZE: i32 = 64;

/// Tensors of one safetensors file. Taking a tensor releases the file's handle to it.
pub struct Weights(HashMap<String, Array>);

impl Weights {
    pub fn open(path: &Path) -> Result<Self> {
        Array::load_safetensors(path)
            .map(Self)
            .with_context(|| format!("Could not read {}", path.display()))
    }

    pub fn take(&mut self, name: &str) -> Result<Array> {
        self.take_optional(name)
            .with_context(|| format!("The model files lack {name}"))
    }

    pub fn take_optional(&mut self, name: &str) -> Option<Array> {
        self.0.remove(name)
    }

    pub fn take_as(&mut self, name: &str, dtype: Dtype) -> Result<Array> {
        Ok(self.take(name)?.as_dtype(dtype)?)
    }
}

/// A linear layer without bias, full precision or affine-quantized.
pub enum Linear {
    Full(Array),
    Quantized(Quantized),
}

pub struct Quantized {
    weight: Array,
    scales: Array,
    biases: Array,
    bits: i32,
}

impl Quantized {
    fn new(weight: &Array, bits: i32) -> Result<Self> {
        let options = ops::QuantizeOptions {
            group_size: Some(GROUP_SIZE),
            bits: Some(bits),
            ..Default::default()
        };
        let (weight, scales, biases) = ops::quantize(weight, options)?;
        let biases = biases.context("Affine quantization returned no biases")?;
        Ok(Self {
            weight,
            scales,
            biases,
            bits,
        })
    }

    /// The published 4-bit and 8-bit checkpoints store the packed words next to scales and biases.
    fn stored(weights: &mut Weights, name: &str, weight: Array) -> Result<Self> {
        let scales = weights.take(&format!("{name}.scales"))?;
        let biases = weights.take(&format!("{name}.biases"))?;
        let bits = weight.dim(-1) * 32 / (scales.dim(-1) * GROUP_SIZE);
        Ok(Self {
            weight,
            scales,
            biases,
            bits,
        })
    }

    fn rows(&self, ids: &Array) -> Self {
        Self {
            weight: self.weight.index(ids),
            scales: self.scales.index(ids),
            biases: self.biases.index(ids),
            bits: self.bits,
        }
    }

    fn matmul(&self, x: &Array) -> Result<Array> {
        let options = QuantizedMatmulOptions {
            transpose: true,
            group_size: Some(GROUP_SIZE),
            bits: Some(self.bits),
            ..Default::default()
        };
        Ok(ops::quantized_matmul(
            x,
            &self.weight,
            &self.scales,
            &self.biases,
            options,
        )?)
    }

    fn dequantize(&self) -> Result<Array> {
        let options = ops::DequantizeOptions {
            group_size: Some(GROUP_SIZE),
            bits: Some(self.bits),
            ..Default::default()
        };
        Ok(ops::dequantize(
            &self.weight,
            &self.scales,
            &self.biases,
            options,
        )?)
    }
}

impl Linear {
    /// `bits` quantizes a full-precision layer while loading; stored precision always wins.
    pub fn load(weights: &mut Weights, name: &str, bits: Option<i32>) -> Result<Self> {
        let weight = weights.take(&format!("{name}.weight"))?;
        if weight.dtype() == Dtype::Uint32 {
            return Ok(Self::Quantized(Quantized::stored(weights, name, weight)?));
        }
        match bits {
            Some(bits) => Ok(Self::Quantized(Quantized::new(&weight, bits)?)),
            None => Ok(Self::Full(weight)),
        }
    }

    pub fn forward(&self, x: &Array) -> Result<Array> {
        match self {
            Self::Full(weight) => Ok(x.matmul(weight.t())?),
            Self::Quantized(quantized) => quantized.matmul(x),
        }
    }

    /// Keep only these output rows. Quantization is per row, so the kept rows stay exact.
    pub fn rows(&self, ids: &Array) -> Self {
        match self {
            Self::Full(weight) => Self::Full(weight.index(ids)),
            Self::Quantized(quantized) => Self::Quantized(quantized.rows(ids)),
        }
    }

    pub fn row_count(&self) -> u32 {
        self.arrays()[0].dim(0) as u32
    }

    /// Use the layer as an embedding table.
    pub fn lookup(&self, ids: &Array) -> Result<Array> {
        match self.rows(ids) {
            Self::Full(rows) => Ok(rows),
            Self::Quantized(rows) => rows.dequantize(),
        }
    }

    pub fn arrays(&self) -> Vec<&Array> {
        match self {
            Self::Full(weight) => vec![weight],
            Self::Quantized(q) => vec![&q.weight, &q.scales, &q.biases],
        }
    }
}

/// RMS normalization that computes at the precision of its weight and returns the input's.
pub struct Norm {
    weight: Array,
    eps: f32,
}

impl Norm {
    pub fn new(weight: Array, eps: f32) -> Self {
        Self { weight, eps }
    }

    /// Original Qwen3.5 tensors store the offset from one; adding it in FP32 avoids rounding.
    pub fn from_offset(weight: &Array, eps: f32) -> Result<Self> {
        let weight = weight.as_dtype(Dtype::Float32)? + Array::from_f32(1.0);
        Ok(Self { weight, eps })
    }

    pub fn forward(&self, x: &Array) -> Result<Array> {
        let y = fast::rms_norm(
            x.as_dtype(self.weight.dtype())?,
            Some(&self.weight),
            self.eps,
        )?;
        Ok(y.as_dtype(x.dtype())?)
    }

    pub fn array(&self) -> &Array {
        &self.weight
    }
}
