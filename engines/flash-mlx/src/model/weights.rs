use super::lora::{Branch, Pair};
use anyhow::{ensure, Context, Result};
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
#[derive(Clone)]
pub enum Linear {
    Full(Array),
    Quantized(Quantized),
}

#[derive(Clone)]
pub struct Quantized {
    weight: Array,
    scales: Array,
    biases: Array,
    bits: i32,
    /// Computed next to the packed weights, which stay as they are.
    adapter: Option<Branch>,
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
            adapter: None,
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
            adapter: None,
        })
    }

    /// Only tables are read by row, and adapters change projections only.
    fn rows(&self, ids: &Array) -> Self {
        Self {
            weight: self.weight.index(ids),
            scales: self.scales.index(ids),
            biases: self.biases.index(ids),
            bits: self.bits,
            adapter: None,
        }
    }

    /// `[output, input]` of the weight before it was packed.
    fn shape(&self) -> [i32; 2] {
        [self.scales.dim(0), self.scales.dim(1) * GROUP_SIZE]
    }

    fn matmul(&self, x: &Array) -> Result<Array> {
        let options = QuantizedMatmulOptions {
            transpose: true,
            group_size: Some(GROUP_SIZE),
            bits: Some(self.bits),
            ..Default::default()
        };
        let output = ops::quantized_matmul(x, &self.weight, &self.scales, &self.biases, options)?;
        Ok(match &self.adapter {
            Some(branch) => output + branch.forward(x)?,
            None => output,
        })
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

    /// `[output, input]` of the weight.
    pub fn shape(&self) -> [i32; 2] {
        match self {
            Self::Full(weight) => [weight.dim(0), weight.dim(1)],
            Self::Quantized(quantized) => quantized.shape(),
        }
    }

    /// Whether a LoRA pair takes the place of an earlier one instead of adding to it.
    pub fn exchanges_pairs(&self) -> bool {
        matches!(self, Self::Quantized(_))
    }

    /// Change what the layer computes by a LoRA pair: worked into a full-precision weight, next
    /// to a quantized one.
    pub fn attach(&mut self, pair: &Pair) -> Result<()> {
        let shape = self.shape();
        ensure!(
            pair.shape() == shape,
            "The matrices give {:?}, the model has {shape:?}",
            pair.shape()
        );
        match self {
            Self::Full(weight) => *weight = pair.merged(weight)?,
            Self::Quantized(quantized) => {
                quantized.adapter = Some(pair.beside(quantized.scales.dtype())?);
            }
        }
        Ok(())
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
            Self::Quantized(q) => [&q.weight, &q.scales, &q.biases]
                .into_iter()
                .chain(q.adapter.iter().flat_map(Branch::arrays))
                .collect(),
        }
    }
}

/// RMS normalization that computes at the precision of its weight and returns the input's.
#[derive(Clone)]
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

#[cfg(test)]
mod tests {
    use super::*;

    /// One made-up layer in BF16, as the official files store the diffusion transformer.
    fn weights() -> Weights {
        let values: Vec<f32> = (0..256).map(|index| (index as f32 * 0.7).sin()).collect();
        let weight = Array::from_slice(&values, &[4, 64]);
        let weight = weight.as_dtype(Dtype::Bfloat16).unwrap();
        Weights(HashMap::from([("layer.weight".into(), weight)]))
    }

    #[test]
    fn a_layer_stays_as_published_unless_bits_are_asked_for() {
        let published = weights().take("layer.weight").unwrap();
        let full = Linear::load(&mut weights(), "layer", None).unwrap();
        let Linear::Full(weight) = &full else {
            panic!("The layer was quantized");
        };
        assert_eq!(weight.dtype(), Dtype::Bfloat16);
        let difference = (weight - &published).abs().unwrap().max(None).unwrap();
        let difference = difference.as_dtype(Dtype::Float32).unwrap();
        assert_eq!(difference.item_exact::<f32>(), 0.0);

        let x = ops::ones_dtype(&[1, 64], Dtype::Bfloat16).unwrap();
        let exact = full.forward(&x).unwrap();
        let mut errors = Vec::new();
        for bits in [8, 4] {
            let packed = Linear::load(&mut weights(), "layer", Some(bits)).unwrap();
            assert!(matches!(&packed, Linear::Quantized(quantized) if quantized.bits == bits));
            let output = packed.forward(&x).unwrap();
            assert_eq!(output.dtype(), Dtype::Bfloat16);
            let error = (output - &exact).abs().unwrap().max(None).unwrap();
            errors.push(error.as_dtype(Dtype::Float32).unwrap().item_exact::<f32>());
        }
        assert!(errors[0] < 0.2 && errors[1] < 3.0, "{errors:?}");
    }
}
