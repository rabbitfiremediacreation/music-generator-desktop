//! One of the 24 layers of the decoder.

use super::{
    adapter::Adapter,
    attention::Attention,
    mixer::Mixer,
    weights::{Norm, Weights},
};
use anyhow::Result;
use mlx_rs::{error, ops, Array, Dtype};

/// How the time shifts, scales and gates one part of a layer.
struct Modulation {
    shift: Array,
    scale: Array,
    gate: Array,
}

impl Modulation {
    /// `parts` holds shift, scale and gate in FP32, the result has the given precision.
    fn new(parts: &[Array], precision: Dtype) -> error::Result<Self> {
        Ok(Self {
            shift: parts[0].as_dtype(precision)?,
            scale: (&parts[1] + Array::from_f32(1.0)).as_dtype(precision)?,
            gate: parts[2].as_dtype(precision)?,
        })
    }

    fn enter(&self, x: Array) -> Array {
        x * &self.scale + &self.shift
    }

    fn leave(&self, x: &Array, change: Array) -> Array {
        x + change * &self.gate
    }
}

pub struct Layer {
    own_norm: Norm,
    own: Attention,
    cross_norm: Norm,
    cross: Attention,
    mixer_norm: Norm,
    mixer: Mixer,
    /// Added to the time, `[1, 6, width]` in FP32.
    table: Array,
}

impl Layer {
    pub fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        Ok(Self {
            own_norm: Norm::load(weights, &format!("{name}.self_attn_norm"))?,
            own: Attention::load(weights, &format!("{name}.self_attn"))?,
            cross_norm: Norm::load(weights, &format!("{name}.cross_attn_norm"))?,
            cross: Attention::load(weights, &format!("{name}.cross_attn"))?,
            mixer_norm: Norm::load(weights, &format!("{name}.mlp_norm"))?,
            mixer: Mixer::load(weights, &format!("{name}.mlp"))?,
            table: weights.take_as(&format!("{name}.scale_shift_table"), Dtype::Float32)?,
        })
    }

    /// `adapters` holds the pairs of the two attentions.
    pub fn forward(
        &self,
        x: &Array,
        time: &Array,
        texts: &Array,
        mask: Option<&Array>,
        adapters: [Adapter; 2],
    ) -> error::Result<Array> {
        let parts = ops::split_equal(&self.table + time, 6, 1)?;
        let own = Modulation::new(&parts[..3], x.dtype())?;
        let mixer = Modulation::new(&parts[3..], x.dtype())?;

        let read = own.enter(self.own_norm.forward(x)?);
        let x = own.leave(x, self.own.within(&read, mask, Some(&adapters[0]))?);
        let read = self.cross_norm.forward(&x)?;
        let x = x + self.cross.across(&read, texts, Some(&adapters[1]))?;
        let read = mixer.enter(self.mixer_norm.forward(&x)?);
        Ok(mixer.leave(&x, self.mixer.forward(&read)?))
    }

    pub fn shapes(&self) -> impl Iterator<Item = [i32; 2]> {
        self.own.shapes().into_iter().chain(self.cross.shapes())
    }

    pub fn arrays(&self) -> impl Iterator<Item = &Array> {
        let norms = [&self.own_norm, &self.cross_norm, &self.mixer_norm].map(Norm::array);
        let others = norms
            .into_iter()
            .chain(self.mixer.arrays())
            .chain([&self.table]);
        let attentions = self.own.arrays().chain(self.cross.arrays());
        attentions.chain(others)
    }
}
