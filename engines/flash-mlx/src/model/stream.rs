//! The language model's layers as mlx-lm computes them, for tokens that arrive in pieces.
//!
//! The official runtime samples from these numbers, so the same seed only gives the same song
//! while every operation here has the order and precision of `mlx_lm.models.qwen3_5`. A piece
//! can also be a draft: its rows are computed, and only those that are kept become memory.

use super::{
    kernel::{Call, Kernel},
    qwen::{
        Cache, GatedDelta, Layer, Mixer, CONV_HISTORY, EPS, LINEAR_HEADS, LINEAR_HEAD_DIM,
        LINEAR_WIDTH,
    },
};
use anyhow::Result;
use mlx_rs::{
    fast::{self, ScaledDotProductAttentionMask as Mask, TemplateArg},
    nn, ops,
    ops::indexing::IndexOp,
    Array, Dtype,
};

/// Rows of a draft, as the recurrence read them.
#[derive(Clone)]
struct Draft {
    query: Array,
    key: Array,
    value: Array,
    decay: Array,
    beta: Array,
    /// Convolution input: the history before the draft, then one row per drafted token.
    input: Array,
}

/// What a gated delta layer remembers: the convolution's last inputs and the recurrence state.
#[derive(Clone, Default)]
pub struct Recurrence {
    history: Option<Array>,
    state: Option<Array>,
    draft: Option<Draft>,
}

impl Recurrence {
    /// Make the first `rows` of the draft part of the memory and forget the others.
    fn keep(&mut self, rows: i32, kernel: &Kernel) -> Result<()> {
        let Some(draft) = self.draft.take() else {
            return Ok(());
        };
        let first = |array: &Array| array.index((.., ..rows));
        let state = self.state.take().map_or_else(empty_state, Ok)?;
        let (_, state) = kernel.recur(
            [
                &first(&draft.query),
                &first(&draft.key),
                &first(&draft.value),
                &first(&draft.decay),
                &first(&draft.beta),
            ],
            &state,
        )?;
        self.state = Some(state);
        let history = draft.input.index((.., rows..rows + CONV_HISTORY));
        self.history = Some(history.contiguous()?);
        Ok(())
    }

    fn arrays(&self) -> impl Iterator<Item = &Array> {
        self.history.iter().chain(self.state.iter())
    }
}

fn empty_state() -> Result<Array> {
    Ok(Array::zeros::<f32>(&[
        1,
        LINEAR_HEADS,
        LINEAR_HEAD_DIM,
        LINEAR_HEAD_DIM,
    ])?)
}

/// A way to compute the gated delta recurrence.
pub trait Recur {
    /// Run query, key, value, decay and beta rows on from `state`. Returns output and state.
    fn recur(&self, rows: [&Array; 5], state: &Array) -> Result<(Array, Array)>;
}

impl Recur for Kernel {
    fn recur(&self, rows: [&Array; 5], state: &Array) -> Result<(Array, Array)> {
        let [query, key, value, decay, beta] = rows;
        let time = query.dim(1);
        let mut results = self.run(Call {
            inputs: &[
                query,
                key,
                value,
                decay,
                beta,
                state,
                &Array::from_int(time),
            ],
            template: &[
                ("InT", TemplateArg::Dtype(query.dtype())),
                ("StT", TemplateArg::Dtype(Dtype::Float32)),
                ("Dk", TemplateArg::Int(LINEAR_HEAD_DIM)),
                ("Dv", TemplateArg::Int(LINEAR_HEAD_DIM)),
                ("Hk", TemplateArg::Int(LINEAR_HEADS)),
                ("Hv", TemplateArg::Int(LINEAR_HEADS)),
            ],
            grid: (32, LINEAR_HEAD_DIM / 8, LINEAR_HEADS),
            threadgroup: (32, 2, 1),
            outputs: &[
                (&[1, time, LINEAR_HEADS, LINEAR_HEAD_DIM], query.dtype()),
                (state.shape(), Dtype::Float32),
            ],
        })?;
        let state = results.pop().expect("the kernel has two outputs");
        Ok((results.pop().expect("the kernel has two outputs"), state))
    }
}

/// A scalar the way Python multiplies it into an array: in the array's own precision.
fn like(value: f64, array: &Array) -> Result<Array> {
    Ok(Array::from_f32(value as f32).as_dtype(array.dtype())?)
}

impl GatedDelta {
    /// Mix one piece of a single sequence. A draft (`keep == false`) leaves the memory as it is.
    fn stream(
        &self,
        x: &Array,
        recurrence: &dyn Recur,
        memory: &mut Recurrence,
        keep: bool,
    ) -> Result<Array> {
        let time = x.dim(1);
        let heads = [1, time, LINEAR_HEADS, LINEAR_HEAD_DIM];
        let history = match &memory.history {
            Some(history) => history.clone(),
            None => ops::zeros_dtype(&[1, CONV_HISTORY, 3 * LINEAR_WIDTH], x.dtype())?,
        };
        let input = ops::concatenate(&[history, self.qkv.forward(x)?], 1)?;
        let mixed = nn::silu(ops::conv1d(&input, &self.conv, 1, 0, 1, 3 * LINEAR_WIDTH)?)?;
        let parts = mixed.split_equal(3, -1)?;
        let scale = f64::from(LINEAR_HEAD_DIM).powf(-0.5);
        let unit = |part: &Array, factor: f64| -> Result<Array> {
            let part = part.reshape(&heads)?;
            let eps = (1e-6 * scale * scale) as f32;
            let unit = fast::rms_norm(&part, None, eps)?;
            Ok(like(factor, &unit)? * unit)
        };
        let query = unit(&parts[0], scale * scale)?;
        let key = unit(&parts[1], scale)?;
        let value = parts[2].reshape(&heads)?;
        let step = nn::softplus(self.a.forward(x)? + &self.step_bias)?;
        let decay = ((-&self.decay_rate) * step).exp()?;
        let beta = nn::sigmoid(self.b.forward(x)?)?;
        let state = memory.state.clone().map_or_else(empty_state, Ok)?;
        let (output, state) = recurrence.recur([&query, &key, &value, &decay, &beta], &state)?;
        if keep {
            let history = input.index((.., -CONV_HISTORY.., ..));
            memory.history = Some(history.contiguous()?);
            memory.state = Some(state);
            memory.draft = None;
        } else {
            memory.draft = Some(Draft {
                query,
                key,
                value,
                decay,
                beta,
                input,
            });
        }
        let normalized = fast::rms_norm(&output, Some(&self.norm), EPS)?;
        let gate = nn::silu(
            self.z
                .forward(x)?
                .reshape(&heads)?
                .as_dtype(Dtype::Float32)?,
        )?;
        let gated = (gate * normalized.as_dtype(Dtype::Float32)?).as_dtype(x.dtype())?;
        self.out.forward(&gated.reshape(&[1, time, -1])?)
    }
}

/// What one visit of a layer remembers of the sequence so far.
#[derive(Clone)]
pub enum Memory {
    Attention(Cache),
    Recurrence(Recurrence),
}

impl Memory {
    /// Keep the first `rows` of the last draft of `width` rows.
    pub fn keep(&mut self, rows: i32, width: i32, kernel: &Kernel) -> Result<()> {
        match self {
            Self::Attention(cache) => {
                cache.trim(width - rows);
                Ok(())
            }
            Self::Recurrence(recurrence) => recurrence.keep(rows, kernel),
        }
    }

    /// Arrays to compute between the pieces of a long prompt, so that the graph stays small.
    pub fn arrays(&self) -> Vec<&Array> {
        match self {
            Self::Attention(cache) => cache.arrays().collect(),
            Self::Recurrence(recurrence) => recurrence.arrays().collect(),
        }
    }
}

impl Layer {
    pub fn memory(&self) -> Memory {
        match self.mixer {
            Mixer::Attention(_) => Memory::Attention(Cache::default()),
            Mixer::GatedDelta(_) => Memory::Recurrence(Recurrence::default()),
        }
    }

    /// Run the layer over one piece of the sequence. `keep == false` marks the piece as a draft.
    pub fn stream(
        &self,
        x: &Array,
        recurrence: &dyn Recur,
        memory: &mut Memory,
        keep: bool,
    ) -> Result<Array> {
        let normalized = self.normalize(x)?;
        let mixed = match (&self.mixer, memory) {
            (Mixer::Attention(attention), Memory::Attention(cache)) => {
                let mask = (x.dim(1) > 1).then_some(Mask::Causal);
                attention.forward(&normalized, mask, Some(cache))?.output
            }
            (Mixer::GatedDelta(delta), Memory::Recurrence(memory)) => {
                delta.stream(&normalized, recurrence, memory, keep)?
            }
            _ => anyhow::bail!("The memory belongs to another kind of layer"),
        };
        self.feed_forward(&(x + mixed))
    }
}
