//! Folds a spectrogram into one row per music token.

use crate::model::weights::Weights;
use anyhow::Result;
use mlx_rs::{ops, Array, Dtype};

/// A layer with weights and bias over time and frequency, stored with separate lengths.
pub struct Convolution {
    weight: Array,
    bias: Array,
}

impl Convolution {
    pub fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        let mut take = |part: &str| weights.take_as(&format!("{name}.{part}"), Dtype::Float32);
        let length = take("parametrizations.weight.original0")?;
        let direction = take("parametrizations.weight.original1")?;
        let norm = direction.square()?.sum_axes(&[1, 2, 3], true)?.sqrt()?;
        let weight = direction / norm * length;
        Ok(Self {
            weight: weight.transpose_axes(&[0, 2, 3, 1])?,
            bias: take("bias")?,
        })
    }

    /// Pads so that every `stride` cells give one, the surplus at the end.
    pub fn forward(&self, x: &Array, stride: (i32, i32)) -> Result<Array> {
        let around = |kernel: i32, stride: i32| {
            let total = kernel - stride;
            (total / 2, total - total / 2)
        };
        let padding = [
            (0, 0),
            around(self.weight.dim(1), stride.0),
            around(self.weight.dim(2), stride.1),
            (0, 0),
        ];
        let x = ops::pad(x, &padding[..], None, None)?;
        Ok(ops::conv2d(&x, &self.weight, stride, None, None, None)? + &self.bias)
    }
}

/// `x + sin²(a x) / b` with its own `a` and `b` for each frequency.
struct Snake {
    a: Array,
    inverse_b: Array,
}

impl Snake {
    fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        let mut take = |part: &str| -> Result<Array> {
            let logarithm = weights.take_as(&format!("{name}.{part}"), Dtype::Float32)?;
            Ok(logarithm.reshape(&[1, 1, -1, 1])?)
        };
        Ok(Self {
            a: take("alpha")?.exp()?,
            inverse_b: (-take("beta")?).exp()?,
        })
    }

    fn forward(&self, x: &Array) -> Result<Array> {
        Ok(x + (x * &self.a).sin()?.square()? * &self.inverse_b)
    }
}

/// One step of the pyramid: fewer cells, more channels.
struct Fold {
    stride: (i32, i32),
    first: Snake,
    inner: Convolution,
    second: Snake,
    outer: Convolution,
    /// Missing where nothing changes its size.
    shortcut: Option<Convolution>,
}

impl Fold {
    fn load(weights: &mut Weights, name: &str, stride: (i32, i32), changes: bool) -> Result<Self> {
        let shortcut = changes.then(|| Convolution::load(weights, &format!("{name}.proj")));
        Ok(Self {
            stride,
            shortcut: shortcut.transpose()?,
            first: Snake::load(weights, &format!("{name}.act1"))?,
            inner: Convolution::load(weights, &format!("{name}.conv1"))?,
            second: Snake::load(weights, &format!("{name}.act2"))?,
            outer: Convolution::load(weights, &format!("{name}.conv2"))?,
        })
    }

    /// Mean of each `stride` cells.
    fn pooled(&self, x: &Array) -> Result<Array> {
        let (time, bands) = self.stride;
        let shape = [1, x.dim(1) / time, time, x.dim(2) / bands, bands, x.dim(3)];
        Ok(x.reshape(&shape)?.mean_axes(&[2, 4], None)?)
    }

    fn forward(&self, x: &Array) -> Result<Array> {
        let aside = match &self.shortcut {
            Some(shortcut) => shortcut.forward(&self.pooled(x)?, (1, 1))?,
            None => x.clone(),
        };
        let inner = self.inner.forward(&self.first.forward(x)?, (1, 1))?;
        let outer = self
            .outer
            .forward(&self.second.forward(&inner)?, self.stride)?;
        Ok(outer + aside)
    }
}

/// A dense layer with a bias.
pub struct Dense {
    weight: Array,
    bias: Array,
}

impl Dense {
    pub fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        Ok(Self {
            weight: weights.take_as(&format!("{name}.weight"), Dtype::Float32)?,
            bias: weights.take_as(&format!("{name}.bias"), Dtype::Float32)?,
        })
    }

    pub fn forward(&self, x: &Array) -> Result<Array> {
        Ok(x.matmul(self.weight.t())? + &self.bias)
    }
}

pub struct Pyramid {
    entry: Convolution,
    folds: Vec<Fold>,
    out: Dense,
}

impl Pyramid {
    /// `name` is the size of the windows. The strides over time multiply to four.
    pub fn load(weights: &mut Weights, name: &str, strides: &[(i32, i32)]) -> Result<Self> {
        let entry = Convolution::load(weights, &format!("in_conv_{name}"))?;
        let folds = strides.iter().enumerate();
        let mut folds = folds
            .map(|(index, stride)| {
                Fold::load(weights, &format!("stream_{name}.{index}"), *stride, true)
            })
            .collect::<Result<Vec<_>>>()?;
        if name == "4096" {
            folds.push(Fold::load(weights, "post_4096", (1, 1), false)?);
        }
        let out = Dense::load(weights, &format!("proj_{name}"))?;
        Ok(Self { entry, folds, out })
    }

    pub fn forward(&self, planes: &Array) -> Result<Array> {
        let mut x = self.entry.forward(planes, (1, 1))?;
        for fold in &self.folds {
            x = fold.forward(&x)?;
        }
        let rows = x.swap_axes(2, 3)?.reshape(&[1, x.dim(1), -1])?;
        self.out.forward(&rows)
    }
}
