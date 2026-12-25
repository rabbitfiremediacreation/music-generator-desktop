//! One of the 24 layers of the decoder.

use super::{
    adapter::Adapter,
    attention::Attention,
    mixer::Mixer,
    weights::{Norm, Weights},
};
use anyhow::Result;
use mlx_rs::{error, ops, transforms::checkpoint, Array};
use std::{rc::Rc, slice};

/// How the time shifts, scales and gates one part of a layer.
struct Modulation {
    shift: Array,
    scale: Array,
    gate: Array,
}

impl Modulation {
    /// `parts` holds shift, scale and gate.
    fn new(parts: &[Array]) -> Self {
        Self {
            shift: parts[0].clone(),
            scale: &parts[1] + Array::from_f32(1.0),
            gate: parts[2].clone(),
        }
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
    /// Added to the time, `[1, 6, width]`.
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
            table: weights.take(&format!("{name}.scale_shift_table"))?,
        })
    }

    pub fn forward(
        &self,
        x: &Array,
        time: &Array,
        texts: &Array,
        mask: Option<&Array>,
        adapter: &Adapter,
    ) -> error::Result<Array> {
        let parts = ops::split_equal(&self.table + time, 6, 1)?;
        let own = Modulation::new(&parts[..3]);
        let mixer = Modulation::new(&parts[3..]);

        let read = own.enter(self.own_norm.forward(x)?);
        let x = own.leave(
            x,
            self.own.within(&read, mask, Some(&adapter.attention(0)))?,
        );
        let read = self.cross_norm.forward(&x)?;
        let x = x + self
            .cross
            .across(&read, texts, Some(&adapter.attention(1)))?;
        let read = mixer.enter(self.mixer_norm.forward(&x)?);
        Ok(mixer.leave(&x, self.mixer.forward(&read)?))
    }

    /// The same as `forward`, but computed a second time for the gradients instead of keeping
    /// everything they need until then.
    pub fn forward_sparingly(
        self: &Rc<Self>,
        x: &Array,
        time: &Array,
        texts: &Array,
        mask: Option<&Array>,
        adapter: &Adapter,
    ) -> error::Result<Array> {
        let layer = self.clone();
        let (time, texts, mask) = (time.clone(), texts.clone(), mask.cloned());
        let (factor, keys, first) = (adapter.factor, adapter.keys.cloned(), adapter.first);
        let twice = checkpoint(move |inputs| {
            let adapter = Adapter {
                tensors: &inputs[1..],
                factor,
                keys: keys.as_ref(),
                first,
            };
            let x = layer.forward(&inputs[0], &time, &texts, mask.as_ref(), &adapter)?;
            Ok(vec![x])
        })?;
        let inputs = [slice::from_ref(x), adapter.tensors].concat();
        Ok(twice.apply(&inputs)?.remove(0))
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
