//! The gated delta recurrence from operations MLX can differentiate.
//!
//! The Metal kernel of the generation has no gradient. Token by token, the recurrence would
//! need thousands of operations per layer. Written out, the changes of a block of tokens are the
//! solution of a small lower triangular system, so each block takes a handful of products.

use crate::model::stream::Recur;
use anyhow::Result;
use mlx_rs::{ops, ops::indexing::IndexOp, Array, Dtype};

/// Tokens per block, a power of two.
const BLOCK: i32 = 64;
/// Keeps the logarithm of a vanished decay finite.
const SMALLEST_DECAY: f32 = 1e-30;

pub struct Differentiable {
    /// One where the column's token lies before the row's or is the same.
    lower: Array,
    /// One where it lies before.
    earlier: Array,
    /// For blocks of 1, 2, 4, ... rows: one in the square that joins each two of them.
    joints: Vec<Array>,
}

fn mask(chosen: impl Fn(i32, i32) -> bool) -> Array {
    let cells = (0..BLOCK).flat_map(|row| (0..BLOCK).map(move |column| (row, column)));
    let values: Vec<f32> = cells
        .map(|(row, column)| f32::from(u8::from(chosen(row, column))))
        .collect();
    Array::from_slice(&values, &[BLOCK, BLOCK])
}

/// Query, key, value, decay and beta of one block with the heads first, in FP32.
struct Block {
    query: Array,
    key: Array,
    value: Array,
    /// Logarithm of the decay from the start of the block up to each token.
    faded: Array,
    beta: Array,
}

impl Differentiable {
    pub fn new() -> Self {
        let sizes = (0..BLOCK.ilog2()).map(|level| 1 << level);
        let joint = |size: i32| {
            mask(move |row, column| {
                let (row, column) = (row / size, column / size);
                row % 2 == 1 && column == row - 1
            })
        };
        Self {
            lower: mask(|row, column| column <= row),
            earlier: mask(|row, column| column < row),
            joints: sizes.map(joint).collect(),
        }
    }

    /// Inverse of the matrix with ones on the diagonal and `below` under it: known inverses of
    /// small blocks are joined to blocks twice their size.
    fn inverse(&self, below: &Array) -> Result<Array> {
        let size = below.dim(-1);
        let mut inverse = Array::eye::<f32>(size, None, None)?;
        for joint in &self.joints {
            let joint = below * joint.index((..size, ..size));
            inverse = &inverse - inverse.matmul(joint)?.matmul(&inverse)?;
        }
        Ok(inverse)
    }

    /// Output of one block and the state (`[heads, value, key]`) after it.
    fn block(&self, block: &Block, state: &Array) -> Result<(Array, Array)> {
        let Block {
            query,
            key,
            value,
            faded,
            beta,
        } = block;
        let size = query.dim(1);
        let part = |mask: &Array| mask.index((..size, ..size));
        let since = faded.expand_dims(-1)? - faded.expand_dims(-2)?;
        let decay = ops::minimum(since, Array::from_f32(0.0))?.exp()?;
        let start = faded.exp()?.expand_dims(-1)?;
        let beta = beta.expand_dims(-1)?;
        let (state_t, key_t) = (state.swap_axes(-1, -2)?, key.swap_axes(-1, -2)?);

        let seen = key.matmul(&key_t)? * &decay * part(&self.earlier);
        let missing = value - &start * key.matmul(&state_t)?;
        let change = self.inverse(&(&beta * seen))?.matmul(&beta * missing)?;

        let read = query.matmul(&key_t)? * &decay * part(&self.lower);
        let output = &start * query.matmul(&state_t)? + read.matmul(&change)?;

        let end = decay.index((.., -1, ..)).expand_dims(-1)?;
        let kept = start.index((.., -1.., ..)) * state;
        let state = kept + (end * change).swap_axes(-1, -2)?.matmul(key)?;
        Ok((output, state))
    }
}

/// `[1, time, heads, ...]` as `[heads, time, ...]` in FP32.
fn heads_first(rows: &Array) -> Result<Array> {
    let rows = rows.squeeze_axes(&[0])?.swap_axes(0, 1)?;
    Ok(rows.as_dtype(Dtype::Float32)?)
}

impl Recur for Differentiable {
    fn recur(&self, rows: [&Array; 5], state: &Array) -> Result<(Array, Array)> {
        let [query, key, value, decay, beta] = rows.map(heads_first);
        let (query, key, value, beta) = (query?, key?, value?, beta?);
        let decay = ops::maximum(decay?, Array::from_f32(SMALLEST_DECAY))?.log()?;
        let time = query.dim(1);
        let mut state = state.squeeze_axes(&[0])?;
        let mut outputs = Vec::new();
        for start in (0..time).step_by(BLOCK as usize) {
            let range = start..time.min(start + BLOCK);
            let block = Block {
                query: query.index((.., range.clone())),
                key: key.index((.., range.clone())),
                value: value.index((.., range.clone())),
                faded: decay.index((.., range.clone())).cumsum(1, None, None)?,
                beta: beta.index((.., range)),
            };
            let (output, next) = self.block(&block, &state)?;
            outputs.push(output);
            state = next;
        }
        let output = ops::concatenate(&outputs, 1)?.swap_axes(0, 1)?;
        let output = output.expand_dims(0)?.as_dtype(rows[0].dtype())?;
        Ok((output, state.expand_dims(0)?))
    }
}
