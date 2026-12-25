//! Attention between the frames of a song, or from them to its texts.

use super::{
    adapter::{Adapter, PROJECTIONS},
    weights::{Matrix, Norm, Weights},
};
use anyhow::Result;
use mlx_rs::{
    error,
    fast::{self, ScaledDotProductAttentionMask as Mask},
    Array,
};

const HEAD_WIDTH: i32 = 128;
const ROTATION_BASE: f32 = 1_000_000.0;

pub struct Attention {
    /// In the order of their names.
    projections: [Matrix; 4],
    query_norm: Norm,
    key_norm: Norm,
}

/// `[1, length, heads * width]` to `[1, length, heads, width]`.
fn split(x: &Array) -> error::Result<Array> {
    x.reshape(&[1, x.dim(1), -1, HEAD_WIDTH])
}

fn swap(x: &Array) -> error::Result<Array> {
    x.transpose_axes(&[0, 2, 1, 3])
}

fn rotate(x: &Array) -> error::Result<Array> {
    fast::rope(x, HEAD_WIDTH, false, ROTATION_BASE, 1.0, 0, None)
}

impl Attention {
    pub fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        let projections = PROJECTIONS.map(|part| Matrix::load(weights, &format!("{name}.{part}")));
        let [query, key, value, output] = projections;
        Ok(Self {
            projections: [query?, key?, value?, output?],
            query_norm: Norm::load(weights, &format!("{name}.q_norm"))?,
            key_norm: Norm::load(weights, &format!("{name}.k_norm"))?,
        })
    }

    fn project(&self, index: usize, x: &Array, adapter: Option<&Adapter>) -> error::Result<Array> {
        let output = self.projections[index].forward(x)?;
        match adapter {
            Some(adapter) => output.add(adapter.branch(index, x)?),
            None => Ok(output),
        }
    }

    fn heads(
        &self,
        x: &Array,
        source: &Array,
        adapter: Option<&Adapter>,
    ) -> error::Result<[Array; 3]> {
        let query = self
            .query_norm
            .forward(&split(&self.project(0, x, adapter)?)?)?;
        let key = self
            .key_norm
            .forward(&split(&self.project(1, source, adapter)?)?)?;
        let value = split(&self.project(2, source, adapter)?)?;
        Ok([swap(&query)?, swap(&key)?, swap(&value)?])
    }

    fn attend(
        &self,
        [query, key, value]: [Array; 3],
        mask: Option<&Array>,
        adapter: Option<&Adapter>,
    ) -> error::Result<Array> {
        let scale = (HEAD_WIDTH as f32).powf(-0.5);
        let mask = mask.map(Mask::Array);
        let read = fast::scaled_dot_product_attention(query, key, value, scale, mask, None)?;
        let read = swap(&read)?;
        self.project(3, &read.reshape(&[1, read.dim(1), -1])?, adapter)
    }

    /// Let every frame read the frames `mask` allows.
    pub fn within(
        &self,
        x: &Array,
        mask: Option<&Array>,
        adapter: Option<&Adapter>,
    ) -> error::Result<Array> {
        let [query, key, value] = self.heads(x, x, adapter)?;
        self.attend([rotate(&query)?, rotate(&key)?, value], mask, adapter)
    }

    /// Let every frame read the whole `source`.
    pub fn across(
        &self,
        x: &Array,
        source: &Array,
        adapter: Option<&Adapter>,
    ) -> error::Result<Array> {
        self.attend(self.heads(x, source, adapter)?, None, adapter)
    }

    /// Outputs and inputs of the projections.
    pub fn shapes(&self) -> [[i32; 2]; 4] {
        [0, 1, 2, 3].map(|index| {
            let weight = self.projections[index].array();
            [weight.dim(0), weight.dim(1)]
        })
    }

    pub fn arrays(&self) -> impl Iterator<Item = &Array> {
        let norms = [self.query_norm.array(), self.key_norm.array()];
        self.projections.iter().map(Matrix::array).chain(norms)
    }
}
