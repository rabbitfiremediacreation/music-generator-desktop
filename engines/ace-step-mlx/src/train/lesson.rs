//! The loss of one draw and its gradient by every matrix of the adapter.

use super::draw::Draw;
use crate::model::{adapter::Adapter, Decoder, Song};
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

/// Computes losses and gradients. MLX translates each computation once per length of a song.
pub struct Teacher {
    gradients: Compiled,
    loss: Compiled,
}

fn compiled(function: impl Fn(&[Array]) -> Result<Vec<Array>> + 'static) -> Compiled {
    let mut compiled = compile(function, None);
    Box::new(move |arrays| compiled(arrays))
}

fn inputs(tensors: &[Array], draw: &Draw) -> Vec<Array> {
    tensors.iter().chain(draw.arrays()).cloned().collect()
}

impl Teacher {
    pub fn new(decoder: Rc<Decoder>, factor: f32) -> Self {
        let count = 2 * decoder.pairs();
        let every: Vec<i32> = (0..count as i32).collect();
        let model = decoder.clone();
        let only_loss = move |arrays: &[Array]| -> Result<Vec<Array>> {
            let (tensors, draw) = arrays.split_at(count);
            let draw = Draw::from_arrays(draw);
            let adapter = Adapter::new(tensors, factor, draw.keys.as_ref());
            Ok(vec![loss(&model, &draw, &adapter)?])
        };
        let gradients = move |arrays: &[Array]| -> Result<Vec<Array>> {
            let (tensors, draw) = arrays.split_at(count);
            let draw = Draw::from_arrays(draw);
            let loss = |tensors: &[Array]| -> Result<Vec<Array>> {
                let adapter = Adapter::new(tensors, factor, draw.keys.as_ref());
                Ok(vec![loss(&decoder, &draw, &adapter)?])
            };
            let (mut loss, gradients) = value_and_grad_with_argnums(loss, &every[..])(tensors)?;
            loss.extend(gradients);
            Ok(loss)
        };
        Self {
            gradients: compiled(gradients),
            loss: compiled(only_loss),
        }
    }

    /// The loss and its gradient by every tensor, still to be computed.
    pub fn gradients(&mut self, tensors: &[Array], draw: &Draw) -> Result<(Array, Vec<Array>)> {
        let mut outputs = (self.gradients)(&inputs(tensors, draw))?;
        let gradients = outputs.split_off(1);
        Ok((outputs.remove(0), gradients))
    }

    /// The loss alone, still to be computed. It takes a fraction of the time.
    pub fn loss(&mut self, tensors: &[Array], draw: &Draw) -> Result<Array> {
        Ok((self.loss)(&inputs(tensors, draw))?.remove(0))
    }
}
