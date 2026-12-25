//! The diffusion transformer: noisy latents, time and texts to the direction of the flow.

use super::{
    adapter::{Adapter, PAIRS_PER_LAYER},
    layer::Layer,
    time::Clock,
    weights::{Norm, Projection, Weights},
};
use anyhow::{Context, Result};
use mlx_rs::{error, ops, ops::indexing::IndexOp, transforms::eval, Array, Dtype};
use std::path::Path;

pub const LATENT_WIDTH: i32 = 64;
/// Frames the decoder reads as one.
const PATCH: i32 = 2;
/// Every other layer only reads tokens up to this distance.
const WINDOW: i32 = 128;
/// What the model file calls the number of its layers.
const DEPTH: &str = "acestep-dit.block_count";

/// What stays the same whenever the decoder reads a song.
#[derive(Clone)]
pub struct Song {
    /// `[1, frames, 128]`: where the song is to be made up, and from what.
    pub context: Array,
    /// `[1, tokens, width]`: the texts as the layers read them. Encoded texts can be narrower.
    pub texts: Array,
}

pub struct Decoder {
    input: Projection,
    texts: Projection,
    /// Stands for every token of texts the decoder does not get to see.
    no_text: Array,
    clock: Clock,
    layers: Vec<Layer>,
    norm: Norm,
    /// Added to the time before the output, `[1, 2, width]`.
    table: Array,
    output: Projection,
    /// `[1, 15000, 64]`: ten minutes of silence, which the decoder reads where no music is given.
    silence: Array,
}

/// The input convolution as a matrix over whole patches.
fn load_input(weights: &Weights) -> Result<Projection> {
    let mut input = Projection::load(weights, "decoder.proj_in.1")?;
    let width = input.weight.dim(0);
    let weight = input.weight.transpose_axes(&[0, 2, 1])?;
    input.weight = weight.reshape(&[width, -1])?;
    Ok(input)
}

/// The transposed output convolution as a matrix that writes whole patches.
fn load_output(weights: &Weights) -> Result<Projection> {
    let mut output = Projection::load(weights, "decoder.proj_out.1")?;
    let width = output.weight.dim(0);
    let weight = output.weight.transpose_axes(&[0, 2, 1])?;
    output.weight = weight.reshape(&[width, -1])?.t();
    output.bias = ops::concatenate(&[&output.bias; PATCH as usize], 0)?;
    Ok(output)
}

/// The latents of silence, `[1, 15000, 64]` in FP32.
pub fn silence(weights: &Weights) -> Result<Array> {
    Ok(weights.take("silence_latent")?.expand_dims(0)?)
}

/// Which of `length` tokens lie close enough to read each other.
pub fn window(length: i32) -> error::Result<Array> {
    let places = ops::arange::<_, i32>(0, length, None)?;
    let distances = places.reshape(&[-1, 1])? - &places;
    distances.abs()?.le(Array::from_int(WINDOW))
}

/// The mask of layer `index`: every other layer reads without limit.
pub fn mask(index: usize, window: &Array) -> Option<&Array> {
    index.is_multiple_of(2).then_some(window)
}

impl Decoder {
    /// Load the decoder and leave the rest of the file alone. Its large matrices compute in
    /// `precision`, everything else in FP32.
    pub fn open(path: &Path, precision: Dtype) -> Result<Self> {
        let weights = &Weights::open(path, precision)?;
        let depth = weights.number(DEPTH);
        let depth = depth.context("The model file does not tell its depth")?;
        let decoder = Self {
            input: load_input(weights)?,
            texts: Projection::load(weights, "decoder.condition_embedder")?,
            no_text: weights.take("null_condition_emb")?,
            clock: Clock::load(weights)?,
            layers: (0..depth)
                .map(|index| Layer::load(weights, &format!("decoder.layers.{index}")))
                .collect::<Result<_>>()?,
            norm: Norm::load(weights, "decoder.norm_out")?,
            table: weights.take("decoder.scale_shift_table")?,
            output: load_output(weights)?,
            silence: silence(weights)?,
        };
        eval(decoder.clock.arrays())?;
        Ok(decoder)
    }

    /// How many pairs an adapter of this decoder has.
    pub fn pairs(&self) -> usize {
        self.layers.len() * PAIRS_PER_LAYER
    }

    /// Outputs and inputs of every projection with a pair, in the order of the pairs.
    pub fn shapes(&self) -> Vec<[i32; 2]> {
        self.layers
            .iter()
            .flat_map(|layer| layer.shapes())
            .collect()
    }

    /// The first `length` frames of silence.
    pub fn silence(&self, length: i32) -> Array {
        self.silence.index((.., ..length))
    }

    /// Project encoded texts once for all steps.
    pub fn read_texts(&self, encoded: &Array) -> error::Result<Array> {
        let encoded = encoded.as_dtype(Dtype::Float32)?;
        self.texts.forward(&encoded)
    }

    /// What the decoder reads instead of texts of `length` tokens.
    pub fn no_texts(&self, length: i32) -> error::Result<Array> {
        let token = self.read_texts(&self.no_text)?;
        ops::repeat_axis::<f32>(token, length, 1)
    }

    /// Join context and latents to patches. An odd last frame is filled up with silence.
    fn read_latents(&self, context: &Array, latents: &Array) -> error::Result<Array> {
        let mut joined = ops::concatenate(&[context, latents], -1)?;
        let missing = joined.dim(1) % PATCH;
        if missing > 0 {
            joined = ops::pad(&joined, &[(0, 0), (0, missing), (0, 0)][..], None, None)?;
        }
        let patches = joined.reshape(&[1, joined.dim(1) / PATCH, -1])?;
        self.input.forward(&patches)
    }

    /// The direction at `latents`, `[1, frames, 64]` in FP32, at `time` between 0 and 1.
    pub fn forward(
        &self,
        song: &Song,
        latents: &Array,
        time: &Array,
        adapter: &Adapter,
    ) -> error::Result<Array> {
        let mut x = self.read_latents(&song.context, latents)?;
        let time = self.clock.read(time)?;
        let window = window(x.dim(1))?;
        for (index, layer) in self.layers.iter().enumerate() {
            let (mask, adapter) = (mask(index, &window), adapter.layer(index));
            x = layer.forward(&x, &time.layers, &song.texts, mask, &adapter)?;
        }
        let parts = ops::split_equal(&self.table + &time.output, 2, 1)?;
        let x = self.norm.forward(&x)?;
        let x = x * (&parts[1] + Array::from_f32(1.0)) + &parts[0];
        let frames = self.output.forward(&x)?.reshape(&[1, -1, LATENT_WIDTH])?;
        Ok(frames.index((.., ..latents.dim(1))))
    }
}
