//! Frozen tensors of the published checkpoint.

use anyhow::{Context, Result};
use mlx_rs::{
    error, fast, ops,
    transforms::{custom_vjp, Function},
    Array, Dtype,
};
use std::{collections::HashMap, path::Path, slice};

const EPSILON: f32 = 1e-6;
/// What the products of large matrices compute with. Its steps are eight times finer than those of
/// BF16, and the M5 has units for both. Its small range does not matter, see `product`.
pub const PRECISION: Dtype = Dtype::Float16;

/// Tensors of one safetensors file. MLX reads a tensor only when it is used, so the parts of the
/// file nobody takes cost nothing.
pub struct Weights {
    tensors: HashMap<String, Array>,
    /// What the large matrices compute with. Everything between them is FP32.
    precision: Dtype,
}

impl Weights {
    pub fn open(path: &Path, precision: Dtype) -> Result<Self> {
        let tensors = Array::load_safetensors(path)
            .with_context(|| format!("Could not read {}", path.display()))?;
        Ok(Self { tensors, precision })
    }

    fn take_as(&mut self, name: &str, precision: Dtype) -> Result<Array> {
        let tensor = self.tensors.remove(name);
        let tensor = tensor.with_context(|| format!("The model file lacks {name}"))?;
        Ok(tensor.as_dtype(precision)?)
    }

    /// A tensor in FP32.
    pub fn take(&mut self, name: &str) -> Result<Array> {
        self.take_as(name, Dtype::Float32)
    }
}

/// `x` times `matrix`, both ways in FP32. The product itself uses the precision of the matrix.
/// Every row is scaled to numbers up to one before, because half precision knows neither large
/// activations nor small gradients.
fn product(x: &Array, matrix: &Array) -> error::Result<Array> {
    let size = x.abs()?.max_axis(-1, true)?;
    let size = ops::maximum(&size, Array::from_f32(f32::MIN_POSITIVE))?;
    let scaled = (x / &size).as_dtype(matrix.dtype())?;
    scaled
        .matmul(matrix)?
        .as_dtype(Dtype::Float32)?
        .multiply(size)
}

/// A large frozen matrix without bias.
pub struct Matrix {
    weight: Array,
    product: Function,
}

impl Matrix {
    pub fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        let weight = weights.take_as(&format!("{name}.weight"), weights.precision)?;
        let (forward, backward) = (weight.t(), weight.clone());
        let product = custom_vjp(
            move |x| Ok(vec![product(&x[0], &forward)?]),
            move |_, gradients, _| Ok(vec![product(&gradients[0], &backward)?]),
        )?;
        Ok(Self { weight, product })
    }

    /// `x` and the result are FP32.
    pub fn forward(&self, x: &Array) -> error::Result<Array> {
        Ok(self.product.apply(slice::from_ref(x))?.remove(0))
    }

    pub fn array(&self) -> &Array {
        &self.weight
    }
}

/// A linear layer with bias in FP32.
pub struct Projection {
    pub weight: Array,
    pub bias: Array,
}

impl Projection {
    pub fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        Ok(Self {
            weight: weights.take(&format!("{name}.weight"))?,
            bias: weights.take(&format!("{name}.bias"))?,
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

#[cfg(test)]
mod tests {
    use super::*;
    use mlx_rs::{random, transforms::fallible_vjp};

    /// Relative distance of `value` from `right`.
    fn distance(value: &Array, right: &Array) -> f32 {
        let size = |x: Array| x.square().unwrap().sum(None).unwrap().sqrt().unwrap();
        (size(value - right) / size(right.clone())).item_exact::<f32>()
    }

    /// Half precision ends at 65,504 and knows no steps below 6e-8.
    #[test]
    fn products_keep_huge_activations_and_tiny_gradients() {
        let values = |shape: [i32; 2], seed| {
            random::normal::<f32>(&shape, None, None, &random::key(seed).unwrap()).unwrap()
        };
        let weight = values([48, 32], 1).as_dtype(PRECISION).unwrap();
        let exact = weight.as_dtype(Dtype::Float32).unwrap();
        let x = values([8, 32], 2) * Array::from_f32(1e6);
        let gradient = values([8, 48], 3) * Array::from_f32(1e-12);
        let tensors = HashMap::from([("test.weight".to_owned(), weight)]);
        let mut weights = Weights {
            tensors,
            precision: PRECISION,
        };
        let matrix = Matrix::load(&mut weights, "test").unwrap();
        let forward = |x: &[Array]| Ok(vec![matrix.forward(&x[0])?]);
        let (outputs, gradients) =
            fallible_vjp(forward, slice::from_ref(&x), slice::from_ref(&gradient)).unwrap();
        assert!(distance(&outputs[0], &x.matmul(exact.t()).unwrap()) < 1e-3);
        assert!(distance(&gradients[0], &gradient.matmul(&exact).unwrap()) < 1e-3);
    }
}
