//! The loss of a few music tokens as a function of the adapter's matrices.

use super::{adapter::Layout, recurrence::Differentiable, song::Stretch};
use crate::{
    model::{
        language::{Head, LanguageModel, Sequence},
        lora::Pairs,
        qwen::Layer,
        stream::Memory,
    },
    tokens::Text,
};
use anyhow::{Context, Result};
use mlx_rs::{
    error::Exception,
    nn,
    transforms::{checkpoint, eval, value_and_grad_with_argnums},
    Array, Dtype,
};
use std::rc::Rc;

/// Longest part of the past computed at once.
const PREFILL: usize = 2048;

/// Computes losses and gradients of an adapter on one model.
pub struct Teacher {
    model: LanguageModel,
    layout: Layout,
    /// Tokens the engine chooses from while it writes music, ascending.
    choices: Vec<u32>,
    head: Head,
    recurrence: Rc<Differentiable>,
}

/// Errors inside of a differentiated function travel as MLX errors.
fn inside<T>(result: Result<T>) -> mlx_rs::error::Result<T> {
    result.map_err(|error| Exception::custom(format!("{error:#}")))
}

fn row(ids: &[u32]) -> Array {
    Array::from_slice(ids, &[1, ids.len() as i32])
}

/// Run one visit with matrices that take part in the differentiation.
fn visit(
    layer: &Layer,
    pairs: &Pairs,
    recurrence: &Differentiable,
    memory: &Memory,
    x: &Array,
) -> Result<Array> {
    let mut layer = layer.clone();
    for (name, pair) in pairs {
        layer.attach(name, pair)?;
    }
    layer.stream(x, recurrence, &mut memory.clone(), true)
}

impl Teacher {
    pub fn new(model: LanguageModel, text: &Text, layout: Layout) -> Result<Self> {
        let mut choices: Vec<u32> = text.music().chain(text.stops()).collect();
        choices.sort_unstable();
        Ok(Self {
            head: model.rows_head(&choices)?,
            model,
            layout,
            choices,
            recurrence: Rc::new(Differentiable::new()),
        })
    }

    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    /// Read the past with the engine's own kernels. No gradient flows into it.
    fn read(&mut self, past: &[u32], tensors: &[Array]) -> Result<Sequence> {
        self.model.adapt(&self.layout.pairs(tensors))?;
        let mut sequence = self.model.sequence();
        for part in past.chunks(PREFILL) {
            self.model.forward(&mut sequence, &row(part), &[], true)?;
            eval(sequence.arrays())?;
        }
        Ok(sequence)
    }

    /// Mean cross entropy over the tokens the engine chooses from.
    fn cross_entropy(&self, hidden: &Array, wanted: &[u32]) -> Result<Array> {
        let scores = self.model.score(&self.head, hidden)?;
        let scores = scores.rows.context("The head has no rows")?;
        let chances = nn::log_softmax(scores.as_dtype(Dtype::Float32)?, -1)?;
        let places = wanted.iter().map(|id| self.choices.binary_search(id));
        let places: Vec<u32> = places
            .map(|place| place.map(|place| place as u32))
            .collect::<Result<_, _>>()
            .ok()
            .context("The engine would never write a wanted token")?;
        let wanted = Array::from_slice(&places, &[1, places.len() as i32, 1]);
        Ok(-chances.take_along_axis(wanted, -1)?.mean(None)?)
    }

    /// The loss as the engine computes it while it writes, with `tensors` after a past that was
    /// read with `earlier`.
    #[cfg(test)]
    pub fn loss(&mut self, lesson: &Stretch, earlier: &[Array], tensors: &[Array]) -> Result<f32> {
        let mut sequence = self.read(lesson.past, earlier)?;
        self.model.adapt(&self.layout.pairs(tensors))?;
        let tokens = row(lesson.read);
        let piece = self.model.forward(&mut sequence, &tokens, &[], true)?;
        let loss = self.cross_entropy(&piece.hidden, lesson.wanted)?;
        Ok(loss.item_exact::<f32>())
    }

    /// The hidden states of a lesson from operations with a gradient. Every visit is computed
    /// again on the way back instead of keeping what it computed.
    fn traced(&self, sequence: &Sequence, tokens: &Array, tensors: &[Array]) -> Result<Array> {
        let start = sequence.position();
        let mut numbers = self.model.visits().map(|(number, _)| number);
        let x = self
            .model
            .pass(start, self.model.embed(tokens)?, |index, layer, x| {
                let number = numbers
                    .next()
                    .context("There are more visits than layers")?;
                let (part, places) = self.layout.layer(number);
                let memory = sequence.memories()[index].clone();
                let (layer, recurrence) = (layer.clone(), self.recurrence.clone());
                let again = checkpoint(move |inputs: &[Array]| {
                    let pairs = part.pairs(&inputs[1..]);
                    let output = visit(&layer, &pairs, &recurrence, &memory, &inputs[0]);
                    Ok(vec![inside(output)?])
                })?;
                let inputs = std::iter::once(x).chain(places.iter().map(|place| &tensors[*place]));
                let inputs: Vec<Array> = inputs.cloned().collect();
                Ok(again.apply(&inputs)?.remove(0))
            })?;
        self.model.normalize(&x)
    }

    /// The loss and its gradient by every tensor, still to be computed.
    pub fn gradients(
        &mut self,
        lesson: &Stretch,
        tensors: &[Array],
    ) -> Result<(Array, Vec<Array>)> {
        let sequence = self.read(lesson.past, tensors)?;
        let tokens = row(lesson.read);
        let every: Vec<i32> = (0..tensors.len() as i32).collect();
        let this = &*self;
        let loss = |tensors: &[Array]| -> mlx_rs::error::Result<Vec<Array>> {
            let hidden = inside(this.traced(&sequence, &tokens, tensors))?;
            Ok(vec![inside(this.cross_entropy(&hidden, lesson.wanted))?])
        };
        let (mut loss, gradients) = value_and_grad_with_argnums(loss, &every[..])(tensors)?;
        Ok((loss.remove(0), gradients))
    }
}
