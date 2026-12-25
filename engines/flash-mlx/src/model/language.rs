//! The looped language model: layers 0-7, the shared core 8-15 twice, then 16-23.

use super::{
    kernel::Kernel,
    lora::{Pair, Pairs},
    qwen::{gated_delta_kernel, Format, Layer},
    stream::Memory,
    weights::{Linear, Norm, Weights},
};
use anyhow::{ensure, Context, Result};
use half::bf16;
use mlx_rs::{
    nn, ops,
    ops::indexing::{Ellipsis, IndexOp},
    random,
    transforms::eval,
    Array, Dtype,
};
use serde::Deserialize;
use std::{ops::Range, path::Path};

pub const CONTEXT: usize = 24_576;
const PREFIX: &str = "language_model.model.";
const LAYERS: usize = 24;
const CORE: Range<usize> = 8..16;
const WIDTH: i32 = 2048;
const INITIAL_STATE_SEED: u64 = 42;

#[derive(Deserialize)]
struct LoopConfig {
    injection: String,
    ortho_eps: f32,
}

/// Blends each visit of the shared core with what the first visit wrote.
struct Boundary {
    projection: Array,
    scale: Array,
    decay: Array,
    initial: Array,
    epsilon: Array,
}

impl Boundary {
    fn open(directory: &Path) -> Result<Self> {
        let config: LoopConfig =
            serde_json::from_slice(&std::fs::read(directory.join("config.json"))?)?;
        ensure!(
            config.injection == "orthoinj",
            "Unsupported loop injection {}",
            config.injection
        );
        let mut weights = Weights::open(&directory.join("weights.safetensors"))?;
        let step = nn::softplus(weights.take_as("dt_bias", Dtype::Float32)?)?;
        let rate = weights.take_as("log_a", Dtype::Float32)?.exp()?;
        let key = random::key(INITIAL_STATE_SEED)?;
        let noise = random::normal::<bf16>(&[CONTEXT as i32, WIDTH][..], None, None, &key)?;
        let width = Array::from_f32((WIDTH as f32).sqrt()).as_dtype(Dtype::Bfloat16)?;
        let boundary = Self {
            projection: weights.take_as("projection.weight", Dtype::Bfloat16)?,
            scale: step.as_dtype(Dtype::Bfloat16)?,
            decay: (-(&step * rate)).exp()?.as_dtype(Dtype::Bfloat16)?,
            initial: noise / width,
            epsilon: Array::from_f32(config.ortho_eps),
        };
        eval([
            &boundary.projection,
            &boundary.scale,
            &boundary.decay,
            &boundary.initial,
        ])?;
        Ok(boundary)
    }

    fn write(&self, hidden: &Array) -> Result<Array> {
        Ok(hidden.matmul(self.projection.t())? * &self.scale)
    }

    /// Drop the part of the retained state that points along `write`, then add `write`.
    fn enter(&self, state: &Array, write: &Array) -> Result<Array> {
        let retained = state * &self.decay;
        let value = retained.as_dtype(Dtype::Float32)?;
        let anchor = write.as_dtype(Dtype::Float32)?;
        let overlap = (&value * &anchor).sum_axis(-1, true)?;
        let power = anchor.square()?.sum_axis(-1, true)? + &self.epsilon;
        let orthogonal = value - overlap / power * anchor;
        Ok(orthogonal.as_dtype(retained.dtype())? + write)
    }
}

/// Apply a pair named like `3.self_attn.q_proj`.
fn adapt(layers: &mut [Layer], name: &str, pair: &Pair) -> Result<()> {
    let (index, projection) = name.split_once('.').context("No layer is named")?;
    layers
        .get_mut(index.parse::<usize>()?)
        .context("The language model has no such layer")?
        .attach(projection, pair)
}

pub struct LanguageModel {
    layers: Vec<Layer>,
    table: Linear,
    norm: Norm,
    boundary: Boundary,
    kernel: Kernel,
}

/// The token position and per-visit memory of one running sequence.
pub struct Sequence {
    memories: Vec<Memory>,
    position: i32,
    /// Rows of the last draft, until `keep` decides how many of them stay.
    drafted: i32,
}

/// What the model computed for one piece of the sequence.
pub struct Piece {
    /// Final hidden states, `[1, rows, width]`.
    pub hidden: Array,
    /// Hidden states after the visits the draft model reads, side by side.
    pub taps: Array,
}

/// Which tokens the output head scores.
pub enum Head {
    /// Every token; `mask` holds minus infinity for the ones a stage must not write.
    Masked { mask: Array },
    /// Only `ids`, in ascending order. The other rows of the table are never read.
    Rows { ids: Array, rows: Linear },
}

/// Scores of one piece: over every token, and over the head's own rows if it has any.
pub struct Scores {
    pub every: Array,
    pub rows: Option<Array>,
}

impl LanguageModel {
    /// `adapter` changes the projections of the 24 stored layers, so both passes through the
    /// shared core compute with it.
    pub fn open(directory: &Path, adapter: Option<Pairs>) -> Result<Self> {
        let mut weights = Weights::open(&directory.join("model.safetensors"))?;
        let format = Format {
            original: false,
            bits: None,
        };
        let table = Linear::load(&mut weights, &format!("{PREFIX}embed_tokens"), None)?;
        eval(table.arrays())?;
        let layers = (0..LAYERS)
            .map(|index| Layer::load(&mut weights, PREFIX, index, format))
            .collect::<Result<Vec<_>>>()?;
        let mut model = Self {
            layers,
            table,
            norm: format.norm(&mut weights, &format!("{PREFIX}norm.weight"))?,
            boundary: Boundary::open(&directory.join("loop"))
                .context("Could not read the loop configuration")?,
            kernel: gated_delta_kernel()?,
        };
        model.adapt(&adapter.unwrap_or_default())?;
        Ok(model)
    }

    /// Compute with `pairs` from now on. A pair takes the place of an earlier one if the
    /// projection is quantized.
    pub fn adapt(&mut self, pairs: &Pairs) -> Result<()> {
        for (name, pair) in pairs {
            adapt(&mut self.layers, name, pair)
                .with_context(|| format!("The LoRA does not fit layer {name}"))?;
        }
        Ok(eval(self.layers.iter().flat_map(Layer::arrays))?)
    }

    pub fn vocabulary_size(&self) -> u32 {
        self.table.row_count()
    }

    /// Every projection whose LoRA pair can be exchanged, named like `3.self_attn.q_proj`, with
    /// the shape `[output, input]` of its weight. A full-precision model has none.
    pub fn exchangeable(&mut self) -> Vec<(String, [i32; 2])> {
        let layers = self.layers.iter_mut().enumerate();
        layers
            .flat_map(|(index, layer)| {
                let projections = layer.projections().into_iter();
                let projections = projections.filter(|(_, linear)| linear.exchanges_pairs());
                projections.map(move |(name, linear)| (format!("{index}.{name}"), linear.shape()))
            })
            .collect()
    }

    /// The number and layer behind each of the 32 visits, in the order a token passes them.
    pub fn visits(&self) -> impl Iterator<Item = (usize, &Layer)> {
        let order = (0..CORE.end).chain(CORE).chain(CORE.end..LAYERS);
        order.map(|index| (index, &self.layers[index]))
    }

    pub fn sequence(&self) -> Sequence {
        Sequence {
            memories: self.visits().map(|(_, layer)| layer.memory()).collect(),
            position: 0,
            drafted: 0,
        }
    }

    /// A head that scores everything and rules out the ids from `first` to `last`.
    pub fn masked_head(&self, first: u32, last: u32) -> Result<Head> {
        let size = self.vocabulary_size() as usize;
        let mut mask = vec![0.0_f32; size];
        mask[first as usize..=last as usize].fill(f32::NEG_INFINITY);
        Ok(Head::Masked {
            mask: Array::from_slice(&mask, &[size as i32]),
        })
    }

    /// A head for the ascending `ids` only.
    pub fn rows_head(&self, ids: &[u32]) -> Result<Head> {
        let ids = Array::from_slice(ids, &[ids.len() as i32]);
        let rows = self.table.rows(&ids);
        eval(rows.arrays())?;
        Ok(Head::Rows { ids, rows })
    }

    pub fn score(&self, head: &Head, hidden: &Array) -> Result<Scores> {
        match head {
            Head::Masked { mask } => {
                let every = self.table.forward(hidden)?;
                let mask = mask.as_dtype(every.dtype())?;
                Ok(Scores {
                    every: every + mask,
                    rows: None,
                })
            }
            Head::Rows { ids, rows } => {
                let scored = rows.forward(hidden)?;
                let mut shape = scored.shape().to_vec();
                *shape.last_mut().expect("scores have a last axis") = self.vocabulary_size() as i32;
                let floor = Array::from_f32(f32::NEG_INFINITY).as_dtype(scored.dtype())?;
                let every = ops::broadcast_to(&floor, &shape)?;
                let positions = ops::broadcast_to(ids, scored.shape())?;
                Ok(Scores {
                    every: every.put_along_axis(&positions, &scored, -1)?,
                    rows: Some(scored),
                })
            }
        }
    }

    /// What the layers read for `tokens`.
    pub fn embed(&self, tokens: &Array) -> Result<Array> {
        self.table.lookup(tokens)
    }

    /// Final hidden states of what left the last layer.
    pub fn normalize(&self, x: &Array) -> Result<Array> {
        self.norm.forward(x)
    }

    /// Lead rows that begin at position `start` through every visit in turn, with the loop's
    /// boundary before each visit of the core. `run` computes the numbered visit of a layer.
    pub fn pass(
        &self,
        start: i32,
        mut x: Array,
        mut run: impl FnMut(usize, &Layer, &Array) -> Result<Array>,
    ) -> Result<Array> {
        let mut write = None;
        for (visit, (_, layer)) in self.visits().enumerate() {
            if visit == CORE.start {
                let first = self.boundary.write(&x)?;
                let rows = (start..start + x.dim(1), ..);
                let initial = self.boundary.initial.index(rows).expand_dims(0)?;
                x = self.boundary.enter(&initial, &first)?;
                write = Some(first);
            } else if visit == CORE.end {
                let first = write.as_ref().expect("the first visit wrote");
                x = self.boundary.enter(&x, first)?;
            }
            x = run(visit, layer, &x)?;
        }
        Ok(x)
    }

    /// Run `tokens` (`[1, rows]`) after the sequence. With `keep` they become part of it; a
    /// draft stays open until `Sequence::keep` says how many of its rows remain.
    pub fn forward(
        &self,
        sequence: &mut Sequence,
        tokens: &Array,
        taps: &[usize],
        keep: bool,
    ) -> Result<Piece> {
        self.forward_rows(sequence, self.embed(tokens)?, taps, keep)
    }

    /// The same for `rows` (`[1, rows, width]`) that need not stand for tokens.
    pub fn forward_rows(
        &self,
        sequence: &mut Sequence,
        rows: Array,
        taps: &[usize],
        keep: bool,
    ) -> Result<Piece> {
        let length = rows.dim(1);
        let start = sequence.position;
        ensure!(
            (start + length) as usize <= CONTEXT,
            "The song is too long for the language model"
        );
        let mut tapped = Vec::with_capacity(taps.len());
        let memories = &mut sequence.memories;
        let x = self.pass(start, rows, |visit, layer, x| {
            let x = layer.stream(x, &self.kernel, &mut memories[visit], keep)?;
            if taps.contains(&visit) {
                tapped.push(x.clone());
            }
            Ok(x)
        })?;
        if keep {
            sequence.position += length;
        } else {
            sequence.drafted = length;
        }
        Ok(Piece {
            hidden: self.normalize(&x)?,
            taps: match tapped.len() {
                0 => x.index((Ellipsis, ..0)),
                _ => ops::concatenate(&tapped, -1)?,
            },
        })
    }

    /// Keep the first `rows` of the last draft.
    pub fn keep(&self, sequence: &mut Sequence, rows: i32) -> Result<()> {
        let width = std::mem::take(&mut sequence.drafted);
        for memory in &mut sequence.memories {
            memory.keep(rows, width, &self.kernel)?;
        }
        sequence.position += rows;
        Ok(())
    }
}

impl Sequence {
    pub fn position(&self) -> i32 {
        self.position
    }

    /// The memory of each visit.
    pub fn memories(&self) -> &[Memory] {
        &self.memories
    }

    /// Memory that must be computed between the pieces of a long prompt.
    pub fn arrays(&self) -> impl Iterator<Item = &Array> {
        self.memories.iter().flat_map(Memory::arrays)
    }
}
