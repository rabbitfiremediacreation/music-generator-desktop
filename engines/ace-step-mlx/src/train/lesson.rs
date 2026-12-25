//! The loss of one draw and its gradient by every matrix of the adapter.

use super::draw::Draw;
use crate::model::{
    adapter::{Adapter, TENSORS},
    Decoder, Song,
};
use mlx_rs::{
    error::Result, transforms::compile::compile, transforms::value_and_grad_with_argnums, Array,
};
use std::rc::Rc;

/// Mean squared distance between the direction the decoder sees and the right one.
fn loss(decoder: &Decoder, draw: &Draw, adapter: &Adapter) -> Result<Array> {
    let direction = decoder.forward(&draw.song, &draw.latents, &draw.time, adapter)?;
    (direction - &draw.flow).square()?.mean(None)
}

impl Draw {
    fn arrays(&self) -> impl Iterator<Item = &Array> {
        let fixed = [
            &self.song.context,
            &self.song.texts,
            &self.latents,
            &self.time,
            &self.flow,
        ];
        fixed.into_iter().chain(&self.keys)
    }

    /// The counterpart of `arrays`.
    fn from_arrays(arrays: &[Array]) -> Self {
        let [context, texts, latents, time, flow, keys @ ..] = arrays else {
            unreachable!("a draw has at least five arrays")
        };
        Self {
            song: Song {
                context: context.clone(),
                texts: texts.clone(),
            },
            latents: latents.clone(),
            time: time.clone(),
            flow: flow.clone(),
            keys: keys.first().cloned(),
        }
    }
}

type Compiled = Box<dyn FnMut(&[Array]) -> Result<Vec<Array>>>;

/// Computes losses and gradients. MLX translates the computation once per length of a song.
pub struct Teacher {
    compiled: Compiled,
}

impl Teacher {
    pub fn new(decoder: Rc<Decoder>, factor: f32) -> Self {
        let every: Vec<i32> = (0..TENSORS as i32).collect();
        let gradients = move |arrays: &[Array]| -> Result<Vec<Array>> {
            let (tensors, draw) = arrays.split_at(TENSORS);
            let draw = Draw::from_arrays(draw);
            let loss = |tensors: &[Array]| -> Result<Vec<Array>> {
                let adapter = Adapter::new(tensors, factor, draw.keys.as_ref());
                Ok(vec![loss(&decoder, &draw, &adapter)?])
            };
            let (mut loss, gradients) = value_and_grad_with_argnums(loss, &every[..])(tensors)?;
            loss.extend(gradients);
            Ok(loss)
        };
        let mut compiled = compile(gradients, None);
        Self {
            compiled: Box::new(move |arrays| compiled(arrays)),
        }
    }

    /// The loss and its gradient by every tensor, still to be computed.
    pub fn gradients(&mut self, tensors: &[Array], draw: &Draw) -> Result<(Array, Vec<Array>)> {
        let arrays: Vec<Array> = tensors.iter().chain(draw.arrays()).cloned().collect();
        let mut outputs = (self.compiled)(&arrays)?;
        let gradients = outputs.split_off(1);
        Ok((outputs.remove(0), gradients))
    }
}
