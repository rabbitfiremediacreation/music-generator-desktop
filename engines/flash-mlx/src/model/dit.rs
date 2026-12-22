//! The diffusion transformer: music tokens and text conditions to audio latents, for a whole
//! song at once or window by window.

use super::{
    kernel::Kernel,
    precision::DitPrecision,
    qwen::{gated_delta_kernel, Format, Layer, Mixed},
    weights::{Linear, Norm, Weights},
};
use crate::solver::{solve, Method, Point};
use anyhow::{bail, ensure, Context, Result};
use mlx_rs::{
    error::Exception,
    fast::{self, ScaledDotProductAttentionMask as Mask},
    memory, nn, ops,
    ops::indexing::IndexOp,
    random,
    transforms::{compile::compile, eval},
    Array, Dtype,
};
use std::{
    cell::RefCell,
    f32::consts::E,
    path::{Path, PathBuf},
    rc::Rc,
};

pub const LATENT_WIDTH: i32 = 128;
pub const MUSIC_TOKENS: u32 = 32_768;
const LAYERS: usize = 24;
const WIDTH: i32 = 2048;
const REFINED: std::ops::Range<usize> = 18..24;
const REFINER_ROWS: i32 = 16;
/// Every fifth 25 Hz frame carries a position mark.
const MARK_INTERVAL: i32 = 5;
const CAPTION_LIMIT: usize = 512;
const LYRICS_LIMIT: usize = 2048;

/// Adaptive projected guidance, with the settings of the published `config.json`.
mod guidance {
    pub const MOMENTUM: f32 = -0.75;
    pub const NORM_THRESHOLD: f32 = 2.5;
}

/// A linear layer with bias.
struct Projection {
    weight: Array,
    bias: Array,
}

impl Projection {
    fn load(weights: &mut Weights, name: &str) -> Result<Self> {
        let name = format!("model.{name}");
        Ok(Self {
            weight: weights.take(&format!("{name}.weight"))?,
            bias: weights.take(&format!("{name}.bias"))?,
        })
    }

    /// The patch projections store one slice per frame of a patch; a patch here is one frame.
    fn load_patch(weights: &mut Weights, name: &str) -> Result<Self> {
        let mut projection = Self::load(weights, name)?;
        ensure!(projection.weight.dim(-1) == 1, "Unsupported DiT patch size");
        projection.weight = projection.weight.squeeze_axes(&[-1])?;
        Ok(projection)
    }

    /// The output patch projection is a transposed convolution, stored as `[inputs, outputs, frames]`.
    fn load_transposed_patch(weights: &mut Weights, name: &str) -> Result<Self> {
        let mut projection = Self::load_patch(weights, name)?;
        projection.weight = projection.weight.t();
        Ok(projection)
    }

    /// One fused step: rounding the product before adding the bias costs audible precision in BF16.
    fn forward(&self, x: &Array) -> Result<Array> {
        Ok(ops::addmm(&self.bias, x, self.weight.t(), None, None)?)
    }
}

/// Sixteen learned vectors the last six layers read at every audio position.
struct Refiner {
    key: Array,
    value: Array,
    scale: Array,
}

impl Refiner {
    fn load(weights: &mut Weights, index: usize, heads: i32) -> Result<Self> {
        let mut take = |field: &str| {
            weights
                .take(&format!("model.transformer.layers.{index}.refiner_{field}"))
                .context("Download the current model files: the refiner is missing")
        };
        let (key, value, scale) = (take("key")?, take("value")?, take("scale")?);
        let split = |rows: Array| {
            rows.reshape(&[1, REFINER_ROWS, heads, WIDTH / heads])?
                .transpose_axes(&[0, 2, 1, 3])
        };
        Ok(Self {
            key: split(key)?,
            value: split(value)?,
            scale,
        })
    }

    fn apply(&self, mixed: Mixed, audio_start: i32) -> Result<Array> {
        let q = mixed
            .query
            .index((.., audio_start..))
            .transpose_axes(&[0, 2, 1, 3])?;
        let scale = (q.dim(-1) as f32).powf(-0.5);
        let read =
            fast::scaled_dot_product_attention(q, &self.key, &self.value, scale, None, None)?;
        let read = read
            .transpose_axes(&[0, 2, 1, 3])?
            .reshape(&[1, -1, WIDTH])?;
        let text = mixed.output.index((.., ..audio_start));
        let audio = mixed.output.index((.., audio_start..));
        let change = (read.as_dtype(Dtype::Float32)? * &self.scale).as_dtype(audio.dtype())?;
        Ok(ops::concatenate(&[text, audio + change], 1)?)
    }
}

/// One of the two causal text encoders. It is loaded for one text and released again.
fn encode(path: &Path, name: &str, ids: &[u32], bits: i32, kernel: &Kernel) -> Result<Array> {
    let mut weights = Weights::open(path)?;
    let format = Format {
        original: true,
        bits: Some(bits),
    };
    let table = Linear::load(&mut weights, &format!("{name}.embed_tokens"), Some(bits))?;
    let mut x = table.lookup(&Array::from_slice(ids, &[1, ids.len() as i32]))?;
    x.eval()?;
    drop(table);
    let prefix = format!("{name}.transformer.");
    for index in 0..LAYERS {
        let layer = Layer::load(&mut weights, &prefix, index, format)?;
        let h = &x + layer.mix(&x, kernel, Some(Mask::Causal), None)?.output;
        x = layer.feed_forward(&h)?;
        x.eval()?;
    }
    let x = format
        .norm(&mut weights, &format!("{name}.norm.weight"))?
        .forward(&x)?
        .squeeze_axes(&[0])?;
    x.eval()?;
    memory::clear_cache()?;
    Ok(x)
}

/// The caption and lyrics as the diffusion transformer reads them.
pub struct Condition {
    pub caption: Array,
    pub lyrics: Array,
}

impl Condition {
    pub fn encode(
        directory: &Path,
        mut caption: Vec<u32>,
        mut lyrics: Vec<u32>,
        bits: i32,
    ) -> Result<Self> {
        caption.truncate(CAPTION_LIMIT);
        lyrics.truncate(LYRICS_LIMIT);
        let (path, kernel) = (weights_file(directory), gated_delta_kernel()?);
        Ok(Self {
            caption: encode(&path, "prompt_encoder", &caption, bits, &kernel)?,
            lyrics: encode(&path, "lyrics_encoder", &lyrics, bits, &kernel)?,
        })
    }
}

fn weights_file(directory: &Path) -> PathBuf {
    directory.join("weights.safetensors")
}

pub struct Sampler {
    pub method: Method,
    pub seed: u64,
    pub steps: u32,
    pub guidance: f32,
}

/// Rows of noise the official live path draws for every window, whatever its length.
pub const WINDOW_ROWS: i32 = 768;

/// The frames a window shares with the audio before it.
pub struct Overlap<'a> {
    /// Their latents, `[frames, 128]`.
    pub latents: &'a Array,
    /// How many of the last ones fade into the new result; the others stay as they are.
    pub redo: i32,
}

/// What one pass renders.
pub enum Stretch<'a> {
    /// A complete song, every frame in view of every other.
    Whole,
    /// A window of a longer song, after an optional overlap.
    Window(Option<Overlap<'a>>),
}

/// The weights and the forward pass.
struct Network {
    layers: Vec<(Layer, Option<Refiner>)>,
    norm: Norm,
    kernel: Kernel,
    input: Projection,
    target: Projection,
    source: Projection,
    caption: Projection,
    lyrics: Projection,
    time_in: Projection,
    time_out: Projection,
    output: Projection,
    flow: Projection,
    music_table: Array,
    music_projection: Array,
    mask_table: Array,
    mark_table: Array,
    voice: Array,
    silence: Array,
    null_caption: Array,
    null_lyrics: Array,
}

/// Inputs that stay the same for every step of one song.
struct Song {
    fixed: Array,
    music: Array,
    reverse: Array,
}

impl Network {
    /// `precision` applies to the matrices without bias in the layers, which hold nearly all of
    /// the weights and are the ones the official runtime quantizes in the text encoders. The
    /// rest stays as published: the projections with bias need their one fused step, and the
    /// refiners, tables, norms and convolutions are small.
    fn load(directory: &Path, precision: DitPrecision) -> Result<Self> {
        let weights = &mut Weights::open(&weights_file(directory))?;
        let format = Format {
            original: true,
            bits: precision.bits(),
        };
        let layers = (0..LAYERS)
            .map(|index| {
                let layer = Layer::load(weights, "model.transformer.", index, format)?;
                let heads = if layer.is_attention() { 8 } else { 16 };
                let refiner = REFINED
                    .contains(&index)
                    .then(|| Refiner::load(weights, index, heads))
                    .transpose()?;
                Ok((layer, refiner))
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            layers,
            norm: format.norm(weights, "model.final_norm.weight")?,
            kernel: gated_delta_kernel()?,
            input: Projection::load_patch(weights, "proj_in")?,
            target: Projection::load(weights, "target_proj")?,
            source: Projection::load(weights, "src_proj")?,
            caption: Projection::load(weights, "prompt_proj")?,
            lyrics: Projection::load(weights, "lyric_proj")?,
            time_in: Projection::load(weights, "t_embed.mlp.0")?,
            time_out: Projection::load(weights, "t_embed.mlp.2")?,
            output: Projection::load_transposed_patch(weights, "proj_out")?,
            flow: Projection::load(weights, "flow_head")?,
            music_table: weights.take("model.embeddings.ace_music_token_embed.weight")?,
            music_projection: weights.take("model.embeddings.ace_music_token_proj.weight")?,
            mask_table: weights.take("model.embeddings.mask_embed.weight")?,
            mark_table: weights.take("model.embeddings.time_embed.weight")?,
            voice: weights
                .take("model.vocal_ref_encoder.null_token")?
                .reshape(&[1, -1])?,
            silence: weights.take("silence_latents")?.squeeze_axes(&[0])?,
            null_caption: weights.take("prompt_null_emb")?,
            null_lyrics: weights.take("lyrics_null_emb")?,
        })
    }

    fn text(&self, caption: &Array, lyrics: &Array) -> Result<Array> {
        let parts = [
            self.caption.forward(caption)?,
            self.lyrics.forward(lyrics)?,
            self.voice.clone(),
        ];
        Ok(ops::concatenate(&parts, 0)?)
    }

    fn time_embedding(&self, time: &Array) -> Result<Array> {
        let exponent = Array::arange::<_, f32>(None, 128, None)?
            * Array::from_f32(-(10_000f32.log(E)) / 128.0);
        let theta = exponent.exp()? * time;
        let waves = ops::concatenate(&[theta.cos()?, theta.sin()?], 0)?.expand_dims(0)?;
        let hidden = self.time_in.forward(&waves.as_dtype(Dtype::Bfloat16)?)?;
        self.time_out.forward(&nn::silu(hidden)?)
    }

    /// Run the backbone. Every other recurrent layer reads the sequence from its end.
    fn backbone(&self, mut x: Array, reverse: &Array, audio_start: i32) -> Result<Array> {
        for (index, (layer, refiner)) in self.layers.iter().enumerate() {
            let mut h = layer.normalize(&x)?;
            let backwards = !layer.is_attention() && index % 2 == 1;
            if backwards {
                h = h.take_axis(reverse, 1)?;
            }
            let mut mixed = layer.mix_normalized(&h, &self.kernel, None, None)?;
            if backwards {
                mixed.output = mixed.output.take_axis(reverse, 1)?;
                mixed.query = mixed.query.take_axis(reverse, 1)?;
            }
            let update = match refiner {
                Some(refiner) => refiner.apply(mixed, audio_start)?,
                None => mixed.output,
            };
            x = layer.feed_forward(&(x + update))?;
        }
        self.norm.forward(&x)
    }

    /// The velocity of the audio rows. The inputs are the latent, the song's fixed patches and
    /// music rows, the text rows, the time and the reversed row order.
    fn velocity(&self, inputs: &[Array]) -> Result<Array> {
        let [latent, fixed, music, text, time, reverse] = inputs else {
            bail!("The DiT takes six inputs");
        };
        let target = self.target.forward(&latent.as_dtype(Dtype::Bfloat16)?)?;
        let patches = ops::concatenate(&[&target, fixed], 1)?;
        let audio = self.input.forward(&patches)? + music;
        let sequence = ops::concatenate(&[text, &self.time_embedding(time)?, &audio], 0)?;
        let audio_start = text.dim(0) + 1;
        let hidden = self.backbone(sequence.expand_dims(0)?, reverse, audio_start)?;
        self.flow
            .forward(&self.output.forward(&hidden.index((0, audio_start..)))?)
    }

    /// `open_end` marks every row as music that goes on, as in a window of a longer song.
    fn song(
        &self,
        tokens: &[u32],
        rows: i32,
        text_rows: i32,
        open_end: bool,
    ) -> Result<(Song, Array)> {
        let frames = tokens.len() as i32;
        let positions = || 0..rows;
        let marks: Vec<i32> = positions()
            .map(|row| {
                if row % MARK_INTERVAL == 0 {
                    row / MARK_INTERVAL + 1
                } else {
                    0
                }
            })
            .collect();
        let masks: Vec<i32> = positions()
            .map(|row| i32::from(open_end || row < frames))
            .collect();
        let codes: Vec<u32> = positions()
            .map(|row| tokens[row.min(frames - 1) as usize])
            .collect();
        let source: Vec<i32> = positions().map(|row| row % self.silence.dim(0)).collect();
        let reverse: Vec<i32> = (0..text_rows + 1 + rows).rev().collect();
        let silence = self.silence.index(&Array::from_slice(&source, &[rows]));
        let fixed = ops::concatenate(
            &[
                self.source.forward(&silence.as_dtype(Dtype::Bfloat16)?)?,
                self.mask_table.index(&Array::from_slice(&masks, &[rows])),
                self.mark_table.index(&Array::from_slice(&marks, &[rows])),
            ],
            1,
        )?;
        let music = self.music_table.index(&Array::from_slice(&codes, &[rows]));
        let song = Song {
            fixed,
            music: music.matmul(self.music_projection.t())?,
            reverse: Array::from_slice(&reverse, &[reverse.len() as i32]),
        };
        eval([&song.fixed, &song.music])?;
        Ok((song, silence))
    }

    /// The start of the integration and, for a window with an overlap, its fixed first rows.
    fn start(&self, stretch: &Stretch, frames: i32, silence: &Array, seed: u64) -> Result<Array> {
        let key = random::key(seed)?;
        let normal = |rows: i32| random::normal::<f32>(&[rows, LATENT_WIDTH][..], None, None, &key);
        Ok(match stretch {
            // An odd length gets one more row that holds silence and is cut off at the end.
            Stretch::Whole => ops::concatenate(&[normal(frames)?, silence.index(frames..)], 0)?,
            // The official runtime computes its padding rows but keeps them out of every
            // other row's view, so leaving them out gives the same frames.
            Stretch::Window(_) => normal(WINDOW_ROWS)?.index(..frames),
        })
    }
}

type Forward = Box<dyn FnMut(&[Array]) -> Result<Vec<Array>, Exception>>;

pub struct Dit {
    network: Rc<Network>,
    /// `Network::velocity` as one compiled graph per input shape, as the official runtime
    /// runs it: MLX then fuses the many small steps between the matrix products.
    forward: RefCell<Forward>,
}

impl Dit {
    pub fn open(directory: &Path, precision: DitPrecision) -> Result<Self> {
        let network = Rc::new(Network::load(directory, precision)?);
        // Quantizing leaves the buffers of the published weights in MLX's cache.
        if precision.bits().is_some() {
            memory::clear_cache()?;
        }
        let traced = network.clone();
        let velocity = move |inputs: &[Array]| {
            let velocity = traced.velocity(inputs);
            velocity
                .map(|velocity| vec![velocity])
                .map_err(|error| Exception::custom(format!("{error:#}")))
        };
        Ok(Self {
            network,
            forward: RefCell::new(Box::new(compile(velocity, None))),
        })
    }

    fn velocity(&self, latent: &Array, song: &Song, text: &Array, time: f32) -> Result<Array> {
        let inputs = [
            latent.clone(),
            song.fixed.clone(),
            song.music.clone(),
            text.clone(),
            Array::from_f32(time),
            song.reverse.clone(),
        ];
        let mut outputs = (self.forward.borrow_mut())(&inputs)?;
        outputs.pop().context("The DiT returned nothing")
    }

    /// Integrate from noise to latents, `[frames, 128]`. `progress` is called after each step
    /// and ends the computation with an error.
    pub fn generate(
        &self,
        tokens: &[u32],
        condition: &Condition,
        sampler: &Sampler,
        stretch: Stretch,
        progress: impl FnMut(u32) -> Result<()>,
    ) -> Result<Array> {
        ensure!(
            !tokens.is_empty() && tokens.iter().all(|token| *token < MUSIC_TOKENS),
            "Invalid music tokens"
        );
        let frames = tokens.len() as i32;
        let (rows, overlap) = match &stretch {
            Stretch::Whole => (frames + frames % 2, None),
            Stretch::Window(overlap) => (frames, overlap.as_ref()),
        };
        ensure!(
            matches!(stretch, Stretch::Whole) || frames <= WINDOW_ROWS,
            "The window is too long"
        );
        let held = overlap.map_or(0, |overlap| overlap.latents.dim(0) - overlap.redo);
        ensure!(
            overlap.is_none_or(|overlap| held >= 0 && overlap.latents.dim(0) < frames),
            "The overlap does not fit the window"
        );
        let text = self.network.text(&condition.caption, &condition.lyrics)?;
        let null = self.network.text(
            &ops::broadcast_to(&self.network.null_caption, condition.caption.shape())?,
            &ops::broadcast_to(&self.network.null_lyrics, condition.lyrics.shape())?,
        )?;
        let open_end = matches!(stretch, Stretch::Window(_));
        let (song, silence) = self.network.song(tokens, rows, text.dim(0), open_end)?;
        let noise = self
            .network
            .start(&stretch, frames, &silence, sampler.seed)?;
        let valid: Vec<f32> = (0..rows)
            .map(|row| f32::from(u8::from(row < frames)))
            .collect();
        let valid = Array::from_slice(&valid, &[rows, 1]);
        let mut momentum = ops::zeros_dtype(&[rows, LATENT_WIDTH], Dtype::Bfloat16)?;
        // The held rows follow the straight line from the noise to their known latents.
        let hold = |state: &Array, time: f32| -> Result<Array> {
            let Some(overlap) = overlap.filter(|_| held > 0) else {
                return Ok(state.clone());
            };
            let known = overlap.latents.index(..held) * Array::from_f32(1.0 - time)
                + noise.index(..held) * Array::from_f32(time);
            Ok(ops::concatenate(&[known, state.index(held..)], 0)?)
        };

        let velocity = |state: &Array, time: f32, point: Point| -> Result<Array> {
            let state = hold(state, time)?;
            let conditioned = self.velocity(&state, &song, &text, time)?;
            if sampler.guidance == 1.0 {
                return Ok(conditioned.as_dtype(Dtype::Float32)? * &valid);
            }
            let free = self.velocity(&state, &song, &null, time)?;
            let (guided, delta) = guide(&conditioned, &free, &momentum, &valid, sampler.guidance)?;
            if point == Point::Start {
                eval([&guided, &delta])?;
                momentum = delta;
            }
            Ok(guided)
        };
        let state = solve(
            sampler.method,
            noise.clone(),
            sampler.steps,
            velocity,
            progress,
        )?;
        let latent = match overlap {
            Some(overlap) => join(overlap, &state.index(..frames))?,
            None => state.index(..frames),
        };
        latent.eval()?;
        Ok(latent)
    }
}

/// Put the overlap before the new frames, fading its last `redo` rows into the new result.
fn join(overlap: &Overlap, result: &Array) -> Result<Array> {
    let (known, redo) = (overlap.latents.dim(0), overlap.redo);
    let held = known - redo;
    if redo == 0 {
        return Ok(ops::concatenate(
            &[overlap.latents, &result.index(held..)],
            0,
        )?);
    }
    let weights: Vec<f32> = (0..redo)
        .map(|row| row as f32 / (redo - 1).max(1) as f32)
        .collect();
    let new = Array::from_slice(&weights, &[redo, 1]);
    let old = Array::from_f32(1.0) - &new;
    let faded = overlap.latents.index(held..) * old + result.index(held..known) * new;
    Ok(ops::concatenate(
        &[overlap.latents.index(..held), faded, result.index(known..)],
        0,
    )?)
}

/// Guidance that keeps only the part of the change orthogonal to the conditioned prediction.
fn guide(
    conditioned: &Array,
    free: &Array,
    momentum: &Array,
    valid: &Array,
    scale: f32,
) -> Result<(Array, Array)> {
    let dtype = conditioned.dtype();
    let bf16 = |value: f32| Array::from_f32(value).as_dtype(dtype);
    let valid_rows = valid.as_dtype(dtype)?;
    let delta = ((conditioned - free) + momentum * bf16(guidance::MOMENTUM)?) * valid_rows;
    let value = delta.as_dtype(Dtype::Float32)?;
    let norm = value.square()?.sum_axis(0, false)?.sqrt()?;
    let factor = ops::minimum(
        Array::from_f32(1.0),
        Array::from_f32(guidance::NORM_THRESHOLD) / ops::maximum(norm, Array::from_f32(1e-12))?,
    )?;
    let value = value * factor;
    let direction = conditioned.as_dtype(Dtype::Float32)? * valid;
    let length = direction.square()?.sum_axis(0, false)?.sqrt()?;
    let unit = direction / ops::maximum(length, Array::from_f32(1e-12))?;
    let parallel = (&value * &unit).sum_axis(0, false)? * unit;
    let guided = conditioned + (value - parallel).as_dtype(dtype)? * bf16(scale - 1.0)?;
    Ok((guided.as_dtype(Dtype::Float32)? * valid, delta))
}
