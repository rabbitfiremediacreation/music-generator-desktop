//! Qwen3.5 decoder layers, shared by the language model, the text encoders and the DiT.

use super::{
    kernel::{Call, Kernel},
    lora::Pair,
    weights::{Linear, Norm, Weights},
};
use anyhow::{Context, Result};
use mlx_rs::{
    fast::{self, ScaledDotProductAttentionMask as Mask, TemplateArg},
    nn, ops,
    ops::indexing::{Ellipsis, IndexMutOp, IndexOp},
    Array, Dtype,
};

pub const FULL_ATTENTION_INTERVAL: usize = 4;
pub(super) const EPS: f32 = 1e-6;
const ATTENTION_HEADS: i32 = 8;
const KEY_VALUE_HEADS: i32 = 2;
const HEAD_DIM: i32 = 256;
const ROTARY_DIM: i32 = HEAD_DIM / 4;
const ROPE_THETA: f32 = 10_000_000.0;
pub(super) const LINEAR_HEADS: i32 = 16;
pub(super) const LINEAR_HEAD_DIM: i32 = 128;
pub(super) const LINEAR_WIDTH: i32 = LINEAR_HEADS * LINEAR_HEAD_DIM;
pub(super) const CONV_HISTORY: i32 = 3;
const CACHE_STEP: i32 = 256;

/// How a checkpoint stores its normalization and convolution tensors.
#[derive(Clone, Copy)]
pub struct Format {
    /// Original tensors: norms as offsets from one, convolutions as `[channels, 1, taps]`.
    pub original: bool,
    /// Quantize full-precision linear layers while loading.
    pub bits: Option<i32>,
}

impl Format {
    pub fn norm(self, weights: &mut Weights, name: &str) -> Result<Norm> {
        let weight = weights.take(name)?;
        if self.original {
            Norm::from_offset(&weight, EPS)
        } else {
            Ok(Norm::new(weight, EPS))
        }
    }

    fn convolution(self, weights: &mut Weights, name: &str) -> Result<Array> {
        let weight = weights.take(name)?;
        Ok(if self.original {
            weight.swap_axes(1, 2)?
        } else {
            weight
        })
    }
}

/// What one layer remembers between calls while tokens arrive one by one.
#[derive(Clone, Default)]
pub struct Cache {
    first: Option<Array>,
    second: Option<Array>,
    length: i32,
}

impl Cache {
    pub fn arrays(&self) -> impl Iterator<Item = &Array> {
        self.first.iter().chain(self.second.iter())
    }

    /// Forget the newest `rows` again. Their values stay in the buffer until they are overwritten.
    pub(super) fn trim(&mut self, rows: i32) {
        self.length -= rows;
    }

    /// Write `value` at `start` and return everything up to its end, without counting it in.
    pub(super) fn preview(&mut self, key: &Array, value: &Array) -> Result<(Array, Array)> {
        Ok((
            Self::extend(&mut self.first, key, self.length)?,
            Self::extend(&mut self.second, value, self.length)?,
        ))
    }

    /// Append rotated keys and values of new positions.
    pub(super) fn append(&mut self, key: &Array, value: &Array) -> Result<()> {
        self.preview(key, value)?;
        self.length += key.dim(2);
        Ok(())
    }

    /// Grow in blocks instead of copying the whole song for every token.
    fn extend(slot: &mut Option<Array>, value: &Array, start: i32) -> Result<Array> {
        let end = start + value.dim(2);
        let capacity = slot.as_ref().map_or(0, |buffer| buffer.dim(2));
        if end > capacity {
            let mut shape = value.shape().to_vec();
            shape[2] = (end - capacity + CACHE_STEP - 1) / CACHE_STEP * CACHE_STEP;
            let space = ops::zeros_dtype(&shape, value.dtype())?;
            *slot = Some(match slot.take() {
                Some(buffer) => ops::concatenate(&[buffer, space], 2)?,
                None => space,
            });
        }
        let buffer = slot.as_mut().expect("the buffer was just allocated");
        buffer.index_mut((.., .., start..end), value);
        Ok(buffer.index((.., .., ..end)))
    }
}

/// The mixed output and the query the DiT's refiner reads, as `[batch, time, heads, dim]`.
pub struct Mixed {
    pub output: Array,
    pub query: Array,
}

#[derive(Clone)]
pub(super) struct Attention {
    q: Linear,
    k: Linear,
    v: Linear,
    o: Linear,
    q_norm: Norm,
    k_norm: Norm,
}

impl Attention {
    fn load(weights: &mut Weights, name: &str, format: Format) -> Result<Self> {
        let mut linear = |part: &str| Linear::load(weights, &format!("{name}.{part}"), format.bits);
        let (q, k, v, o) = (
            linear("q_proj")?,
            linear("k_proj")?,
            linear("v_proj")?,
            linear("o_proj")?,
        );
        Ok(Self {
            q,
            k,
            v,
            o,
            q_norm: format.norm(weights, &format!("{name}.q_norm.weight"))?,
            k_norm: format.norm(weights, &format!("{name}.k_norm.weight"))?,
        })
    }

    pub(super) fn forward(
        &self,
        x: &Array,
        mask: Option<Mask>,
        cache: Option<&mut Cache>,
    ) -> Result<Mixed> {
        let (batch, time) = (x.dim(0), x.dim(1));
        let offset = cache.as_ref().map_or(0, |cache| cache.length);
        let rotate = |value: Array| {
            let value = value.transpose_axes(&[0, 2, 1, 3])?;
            fast::rope(value, ROTARY_DIM, false, ROPE_THETA, 1.0, offset, None)
        };
        let projected = self
            .q
            .forward(x)?
            .reshape(&[batch, time, ATTENTION_HEADS, -1])?;
        let gate = projected
            .index((Ellipsis, HEAD_DIM..))
            .reshape(&[batch, time, -1])?;
        let q = rotate(
            self.q_norm
                .forward(&projected.index((Ellipsis, ..HEAD_DIM)))?,
        )?;
        let k = self
            .k
            .forward(x)?
            .reshape(&[batch, time, KEY_VALUE_HEADS, -1])?;
        let mut k = rotate(self.k_norm.forward(&k)?)?;
        let v = self
            .v
            .forward(x)?
            .reshape(&[batch, time, KEY_VALUE_HEADS, -1])?;
        let mut v = v.transpose_axes(&[0, 2, 1, 3])?;
        if let Some(cache) = cache {
            k = Cache::extend(&mut cache.first, &k, offset)?;
            v = Cache::extend(&mut cache.second, &v, offset)?;
            cache.length += time;
        }
        let scale = (HEAD_DIM as f32).powf(-0.5);
        let mixed = fast::scaled_dot_product_attention(&q, k, v, scale, mask, None)?;
        let mixed = mixed
            .transpose_axes(&[0, 2, 1, 3])?
            .reshape(&[batch, time, -1])?;
        Ok(Mixed {
            output: self.o.forward(&(mixed * nn::sigmoid(gate)?))?,
            query: q.transpose_axes(&[0, 2, 1, 3])?,
        })
    }

    fn arrays(&self) -> Vec<&Array> {
        let linears = [&self.q, &self.k, &self.v, &self.o];
        let norms = [self.q_norm.array(), self.k_norm.array()];
        linears
            .iter()
            .flat_map(|linear| linear.arrays())
            .chain(norms)
            .collect()
    }
}

#[derive(Clone)]
pub(super) struct GatedDelta {
    pub(super) qkv: Linear,
    pub(super) z: Linear,
    pub(super) a: Linear,
    pub(super) b: Linear,
    pub(super) out: Linear,
    pub(super) conv: Array,
    pub(super) norm: Array,
    pub(super) decay_rate: Array,
    pub(super) step_bias: Array,
}

impl GatedDelta {
    fn load(weights: &mut Weights, name: &str, format: Format) -> Result<Self> {
        let log_rate = weights.take_as(&format!("{name}.A_log"), Dtype::Float32)?;
        let mut linear = |part: &str| Linear::load(weights, &format!("{name}.{part}"), format.bits);
        let (qkv, z, a) = (
            linear("in_proj_qkv")?,
            linear("in_proj_z")?,
            linear("in_proj_a")?,
        );
        let (b, out) = (linear("in_proj_b")?, linear("out_proj")?);
        Ok(Self {
            qkv,
            z,
            a,
            b,
            out,
            conv: format.convolution(weights, &format!("{name}.conv1d.weight"))?,
            norm: weights.take(&format!("{name}.norm.weight"))?,
            decay_rate: log_rate.exp()?,
            step_bias: weights.take(&format!("{name}.dt_bias"))?,
        })
    }

    /// Scale to unit length; `epsilon` keeps silent heads finite.
    fn unit(x: &Array) -> Result<Array> {
        let power = x.square()?.sum_axis(-1, true)? + Array::from_f32(1e-6).as_dtype(x.dtype())?;
        Ok(x * power.rsqrt()?)
    }

    fn forward(&self, x: &Array, kernel: &Kernel, cache: Option<&mut Cache>) -> Result<Mixed> {
        let (batch, time) = (x.dim(0), x.dim(1));
        let full = |value: &Array| value.as_dtype(Dtype::Float32);
        let heads = [batch, time, LINEAR_HEADS, LINEAR_HEAD_DIM];
        let (history, state) = match &cache {
            Some(cache) => (cache.first.clone(), cache.second.clone()),
            None => (None, None),
        };
        let history = match history {
            Some(history) => history,
            None => ops::zeros_dtype(&[batch, CONV_HISTORY, 3 * LINEAR_WIDTH], x.dtype())?,
        };
        let state = match state {
            Some(state) => state,
            None => Array::zeros::<f32>(&[batch, LINEAR_HEADS, LINEAR_HEAD_DIM, LINEAR_HEAD_DIM])?,
        };
        let input = ops::concatenate(&[history, self.qkv.forward(x)?], 1)?;
        let qkv = nn::silu(ops::conv1d(&input, &self.conv, 1, 0, 1, 3 * LINEAR_WIDTH)?)?;
        let parts = qkv.split_equal(3, -1)?;
        // The refiner reads the query after the convolution, before it is normalized.
        let query = parts[0].reshape(&heads)?;
        let scale = Array::from_f32((LINEAR_HEAD_DIM as f32).powf(-0.5));
        let q = full(&Self::unit(&query)?)? * scale;
        let k = full(&Self::unit(&parts[1].reshape(&heads)?)?)?;
        let v = full(&parts[2].reshape(&heads)?)?;
        let step = nn::softplus(full(&self.a.forward(x)?)? + &self.step_bias)?;
        let decay = (-(&self.decay_rate * step)).exp()?;
        let beta = full(&nn::sigmoid(self.b.forward(x)?)?)?;

        let mut results = kernel.run(Call {
            inputs: &[&q, &k, &v, &decay, &beta, &state, &Array::from_int(time)],
            template: &[
                ("InT", TemplateArg::Dtype(Dtype::Float32)),
                ("StT", TemplateArg::Dtype(Dtype::Float32)),
                ("Dk", TemplateArg::Int(LINEAR_HEAD_DIM)),
                ("Dv", TemplateArg::Int(LINEAR_HEAD_DIM)),
                ("Hk", TemplateArg::Int(LINEAR_HEADS)),
                ("Hv", TemplateArg::Int(LINEAR_HEADS)),
            ],
            grid: (32, LINEAR_HEAD_DIM / 8, batch * LINEAR_HEADS),
            threadgroup: (32, 2, 1),
            outputs: &[(&heads, Dtype::Float32), (state.shape(), Dtype::Float32)],
        })?;
        let state = results.pop();
        if let Some(cache) = cache {
            let kept = input.index((.., -CONV_HISTORY.., ..));
            cache.first = Some(kept.contiguous()?);
            cache.second = state;
            cache.length += time;
        }
        // Trained with this rounding before the normalization.
        let mixed = full(&results[0].as_dtype(x.dtype())?)?;
        let normalized = fast::rms_norm(&mixed, None, EPS)?.as_dtype(x.dtype())? * &self.norm;
        let gate = nn::silu(full(&self.z.forward(x)?.reshape(&heads)?)?)?;
        let gated = (normalized * gate)
            .as_dtype(x.dtype())?
            .reshape(&[batch, time, -1])?;
        Ok(Mixed {
            output: self.out.forward(&gated)?,
            query,
        })
    }

    fn arrays(&self) -> Vec<&Array> {
        let linears = [&self.qkv, &self.z, &self.a, &self.b, &self.out];
        let others = [&self.conv, &self.norm, &self.decay_rate, &self.step_bias];
        linears
            .iter()
            .flat_map(|linear| linear.arrays())
            .chain(others)
            .collect()
    }
}

#[derive(Clone)]
pub(super) enum Mixer {
    Attention(Attention),
    GatedDelta(GatedDelta),
}

#[derive(Clone)]
pub struct Layer {
    pub(super) mixer: Mixer,
    input_norm: Norm,
    mlp_norm: Norm,
    gate: Linear,
    up: Linear,
    down: Linear,
}

impl Layer {
    pub fn load(weights: &mut Weights, prefix: &str, index: usize, format: Format) -> Result<Self> {
        let name = format!("{prefix}layers.{index}");
        let mixer = if (index + 1).is_multiple_of(FULL_ATTENTION_INTERVAL) {
            Mixer::Attention(Attention::load(
                weights,
                &format!("{name}.self_attn"),
                format,
            )?)
        } else {
            Mixer::GatedDelta(GatedDelta::load(
                weights,
                &format!("{name}.linear_attn"),
                format,
            )?)
        };
        let mut linear =
            |part: &str| Linear::load(weights, &format!("{name}.mlp.{part}"), format.bits);
        let (gate, up, down) = (
            linear("gate_proj")?,
            linear("up_proj")?,
            linear("down_proj")?,
        );
        let layer = Self {
            mixer,
            input_norm: format.norm(weights, &format!("{name}.input_layernorm.weight"))?,
            mlp_norm: format.norm(weights, &format!("{name}.post_attention_layernorm.weight"))?,
            gate,
            up,
            down,
        };
        // Materialize layer by layer so the original tensors are freed as loading goes on.
        mlx_rs::transforms::eval(layer.arrays())?;
        Ok(layer)
    }

    /// The projections of this layer by their names, such as `mlp.up_proj`.
    pub fn projections(&mut self) -> Vec<(&'static str, &mut Linear)> {
        let mut projections = vec![
            ("mlp.gate_proj", &mut self.gate),
            ("mlp.up_proj", &mut self.up),
            ("mlp.down_proj", &mut self.down),
        ];
        match &mut self.mixer {
            Mixer::Attention(attention) => projections.extend([
                ("self_attn.q_proj", &mut attention.q),
                ("self_attn.k_proj", &mut attention.k),
                ("self_attn.v_proj", &mut attention.v),
                ("self_attn.o_proj", &mut attention.o),
            ]),
            Mixer::GatedDelta(delta) => projections.extend([
                ("linear_attn.in_proj_qkv", &mut delta.qkv),
                ("linear_attn.in_proj_z", &mut delta.z),
                ("linear_attn.in_proj_a", &mut delta.a),
                ("linear_attn.in_proj_b", &mut delta.b),
                ("linear_attn.out_proj", &mut delta.out),
            ]),
        }
        projections
    }

    /// Change the projection `name` by a LoRA pair.
    pub fn attach(&mut self, name: &str, pair: &Pair) -> Result<()> {
        let mut projections = self.projections().into_iter();
        let (_, projection) = projections
            .find(|(known, _)| *known == name)
            .context("The language model has no such projection")?;
        projection.attach(pair)
    }

    pub fn is_attention(&self) -> bool {
        matches!(self.mixer, Mixer::Attention(_))
    }

    /// Normalize and mix over time, without the residual.
    pub fn mix(
        &self,
        x: &Array,
        kernel: &Kernel,
        mask: Option<Mask>,
        cache: Option<&mut Cache>,
    ) -> Result<Mixed> {
        self.mix_normalized(&self.normalize(x)?, kernel, mask, cache)
    }

    pub fn normalize(&self, x: &Array) -> Result<Array> {
        self.input_norm.forward(x)
    }

    pub fn mix_normalized(
        &self,
        x: &Array,
        kernel: &Kernel,
        mask: Option<Mask>,
        cache: Option<&mut Cache>,
    ) -> Result<Mixed> {
        match &self.mixer {
            Mixer::Attention(attention) => attention.forward(x, mask, cache),
            Mixer::GatedDelta(delta) => delta.forward(x, kernel, cache),
        }
    }

    /// Apply the gated feed-forward block with its residual.
    pub fn feed_forward(&self, x: &Array) -> Result<Array> {
        let h = self.mlp_norm.forward(x)?;
        let gated = nn::silu(self.gate.forward(&h)?)? * self.up.forward(&h)?;
        Ok(x + self.down.forward(&gated)?)
    }

    pub fn arrays(&self) -> Vec<&Array> {
        let mut arrays = match &self.mixer {
            Mixer::Attention(attention) => attention.arrays(),
            Mixer::GatedDelta(delta) => delta.arrays(),
        };
        for linear in [&self.gate, &self.up, &self.down] {
            arrays.extend(linear.arrays());
        }
        arrays.extend([self.input_norm.array(), self.mlp_norm.array()]);
        arrays
    }
}

/// The recurrence kernel every gated delta layer runs.
pub fn gated_delta_kernel() -> Result<Kernel> {
    Kernel::new(
        "gated_delta_step_packed_btree",
        &["q", "k", "v", "g", "beta", "state_in", "T"],
        &["y", "state_out"],
        include_str!("../kernels/gated_delta.metal"),
    )
}
