//! The draft model: it proposes the next few tokens, which the language model then checks.
//!
//! A block of positions (the last written token, then placeholders) attends to what the
//! language model computed for the sequence so far. Mirrors `mlx_dspark.model` for the
//! published Qwen3 draft checkpoint, operation for operation.

use super::{
    qwen::Cache,
    weights::{Linear, Norm, Weights},
};
use anyhow::{ensure, Context as _, Result};
use mlx_rs::{fast, nn, ops::indexing::IndexOp, transforms::eval, Array};
use serde::Deserialize;
use std::path::Path;

const EPS: f32 = 1e-6;

#[derive(Deserialize)]
struct Config {
    block_size: usize,
    mask_token_id: u32,
    num_hidden_layers: usize,
    num_attention_heads: i32,
    num_key_value_heads: i32,
    head_dim: i32,
    rope_parameters: Rope,
    /// Visits of the looped language model whose hidden states the draft model reads.
    target_layer_ids: Vec<usize>,
}

#[derive(Deserialize)]
struct Rope {
    rope_theta: f32,
}

/// Shapes and constants every attention of the draft model shares.
#[derive(Clone, Copy)]
struct Geometry {
    heads: i32,
    key_value_heads: i32,
    head_dim: i32,
    theta: f32,
}

impl Geometry {
    fn rotate(&self, x: Array, offset: i32) -> Result<Array> {
        Ok(fast::rope(
            x,
            self.head_dim,
            false,
            self.theta,
            1.0,
            offset,
            None,
        )?)
    }

    /// `[1, rows, heads * dim]` as `[1, heads, rows, dim]`.
    fn split(&self, x: Array, heads: i32) -> Result<Array> {
        let rows = x.dim(1);
        Ok(x.reshape(&[1, rows, heads, -1])?
            .transpose_axes(&[0, 2, 1, 3])?)
    }
}

struct Attention {
    q: Linear,
    k: Linear,
    v: Linear,
    o: Linear,
    q_norm: Norm,
    k_norm: Norm,
}

impl Attention {
    /// Normalized keys, still without their position, and values of `x`.
    fn keys_and_values(&self, x: &Array, geometry: &Geometry) -> Result<(Array, Array)> {
        let heads = geometry.key_value_heads;
        let keys = geometry.split(self.k.forward(x)?, heads)?;
        let values = geometry.split(self.v.forward(x)?, heads)?;
        Ok((self.k_norm.forward(&keys)?, values))
    }

    fn remember(
        &self,
        fused: &Array,
        offset: i32,
        cache: &mut Cache,
        geometry: &Geometry,
    ) -> Result<()> {
        let (keys, values) = self.keys_and_values(fused, geometry)?;
        cache.append(&geometry.rotate(keys, offset)?, &values)
    }

    /// Let the block at `offset` attend to the remembered sequence and to itself.
    fn attend(
        &self,
        block: &Array,
        offset: i32,
        cache: &mut Cache,
        geometry: &Geometry,
    ) -> Result<Array> {
        let rows = block.dim(1);
        let queries = self
            .q
            .forward(block)?
            .reshape(&[1, rows, geometry.heads, -1])?;
        let queries = self
            .q_norm
            .forward(&queries)?
            .transpose_axes(&[0, 2, 1, 3])?;
        let queries = geometry.rotate(queries, offset)?;
        let (keys, values) = self.keys_and_values(block, geometry)?;
        let (keys, values) = cache.preview(&geometry.rotate(keys, offset)?, &values)?;
        let scale = (geometry.head_dim as f32).powf(-0.5);
        let mixed = fast::scaled_dot_product_attention(queries, keys, values, scale, None, None)?;
        let mixed = mixed
            .transpose_axes(&[0, 2, 1, 3])?
            .reshape(&[1, rows, -1])?;
        self.o.forward(&mixed)
    }
}

struct Layer {
    attention: Attention,
    input_norm: Norm,
    mlp_norm: Norm,
    gate: Linear,
    up: Linear,
    down: Linear,
}

impl Layer {
    fn load(weights: &mut Weights, index: usize, bits: i32) -> Result<Self> {
        let name = format!("layers.{index}");
        let mut linear = |part: &str| Linear::load(weights, &format!("{name}.{part}"), Some(bits));
        let attention = (
            linear("self_attn.q_proj")?,
            linear("self_attn.k_proj")?,
            linear("self_attn.v_proj")?,
            linear("self_attn.o_proj")?,
        );
        let (gate, up, down) = (
            linear("mlp.gate_proj")?,
            linear("mlp.up_proj")?,
            linear("mlp.down_proj")?,
        );
        let mut norm = |part: &str| -> Result<Norm> {
            Ok(Norm::new(
                weights.take(&format!("{name}.{part}.weight"))?,
                EPS,
            ))
        };
        let layer = Self {
            attention: Attention {
                q: attention.0,
                k: attention.1,
                v: attention.2,
                o: attention.3,
                q_norm: norm("self_attn.q_norm")?,
                k_norm: norm("self_attn.k_norm")?,
            },
            input_norm: norm("input_layernorm")?,
            mlp_norm: norm("post_attention_layernorm")?,
            gate,
            up,
            down,
        };
        eval(layer.arrays())?;
        Ok(layer)
    }

    fn forward(
        &self,
        block: &Array,
        offset: i32,
        cache: &mut Cache,
        geometry: &Geometry,
    ) -> Result<Array> {
        let normalized = self.input_norm.forward(block)?;
        let h = block
            + self
                .attention
                .attend(&normalized, offset, cache, geometry)?;
        let normalized = self.mlp_norm.forward(&h)?;
        let gated = nn::silu(self.gate.forward(&normalized)?)? * self.up.forward(&normalized)?;
        Ok(&h + self.down.forward(&gated)?)
    }

    fn arrays(&self) -> Vec<&Array> {
        let attention = &self.attention;
        let linears = [
            &attention.q,
            &attention.k,
            &attention.v,
            &attention.o,
            &self.gate,
            &self.up,
            &self.down,
        ];
        let norms = [
            &attention.q_norm,
            &attention.k_norm,
            &self.input_norm,
            &self.mlp_norm,
        ];
        linears
            .iter()
            .flat_map(|linear| linear.arrays())
            .chain(norms.iter().map(|norm| norm.array()))
            .collect()
    }
}

/// Keys and values of the sequence so far, one cache per layer.
pub struct Context {
    caches: Vec<Cache>,
}

impl Context {
    /// What to compute while the next round is prepared.
    pub fn arrays(&self) -> impl Iterator<Item = &Array> {
        self.caches.iter().flat_map(Cache::arrays)
    }
}

/// The output head and the bias from the token before, for all tokens or for a stage's rows.
pub struct Proposer {
    head: Linear,
    after: Linear,
}

impl Proposer {
    pub fn scores(&self, hidden: &Array) -> Result<Array> {
        self.head.forward(hidden)
    }
}

pub struct Drafter {
    embed: Linear,
    fuse: Linear,
    fuse_norm: Norm,
    layers: Vec<Layer>,
    norm: Norm,
    before: Linear,
    every: Proposer,
    geometry: Geometry,
    block: usize,
    mask_token: u32,
    taps: Vec<usize>,
}

impl Drafter {
    /// Load the published weights and quantize them to `bits`, as the official runtime does.
    pub fn open(directory: &Path, bits: i32) -> Result<Self> {
        let config: Config = serde_json::from_slice(&std::fs::read(directory.join("config.json"))?)
            .context("Could not read the draft model's configuration")?;
        ensure!(config.block_size > 0, "The draft model has no block");
        let mut weights = Weights::open(&directory.join("model.safetensors"))?;
        let layers = (0..config.num_hidden_layers)
            .map(|index| Layer::load(&mut weights, index, bits))
            .collect::<Result<_>>()?;
        let mut linear = |name: &str| -> Result<Linear> {
            let linear = Linear::load(&mut weights, name, Some(bits))?;
            eval(linear.arrays())?;
            Ok(linear)
        };
        let (embed, fuse) = (linear("embed_tokens")?, linear("fc")?);
        let (before, after) = (
            linear("markov_head.markov_w1")?,
            linear("markov_head.markov_w2")?,
        );
        let head = linear("lm_head")?;
        Ok(Self {
            embed,
            fuse,
            fuse_norm: Norm::new(weights.take("hidden_norm.weight")?, EPS),
            layers,
            norm: Norm::new(weights.take("norm.weight")?, EPS),
            before,
            every: Proposer { head, after },
            geometry: Geometry {
                heads: config.num_attention_heads,
                key_value_heads: config.num_key_value_heads,
                head_dim: config.head_dim,
                theta: config.rope_parameters.rope_theta,
            },
            block: config.block_size,
            mask_token: config.mask_token_id,
            taps: config.target_layer_ids,
        })
    }

    /// Visits of the language model whose states `extend` expects side by side.
    pub fn taps(&self) -> &[usize] {
        &self.taps
    }

    /// Most tokens one block can propose.
    pub fn block(&self) -> usize {
        self.block
    }

    pub fn context(&self) -> Context {
        Context {
            caches: self.layers.iter().map(|_| Cache::default()).collect(),
        }
    }

    /// Remember the language model's tapped states for the positions from `offset` on.
    pub fn extend(&self, context: &mut Context, taps: &Array, offset: i32) -> Result<()> {
        let fused = self.fuse_norm.forward(&self.fuse.forward(taps)?)?;
        for (layer, cache) in self.layers.iter().zip(&mut context.caches) {
            layer
                .attention
                .remember(&fused, offset, cache, &self.geometry)?;
        }
        Ok(())
    }

    /// Hidden states for the `count` tokens after `token`, which sits at position `offset`.
    pub fn draft(
        &self,
        context: &mut Context,
        token: u32,
        offset: i32,
        count: usize,
    ) -> Result<Array> {
        let mut ids = vec![self.mask_token; self.block];
        ids[0] = token;
        let ids = Array::from_slice(&ids, &[1, self.block as i32]);
        let mut hidden = self.embed.lookup(&ids)?;
        for (layer, cache) in self.layers.iter().zip(&mut context.caches) {
            hidden = layer.forward(&hidden, offset, cache, &self.geometry)?;
        }
        Ok(self.norm.forward(&hidden)?.index((0, ..count as i32, ..)))
    }

    /// Scores over every token.
    pub fn every(&self) -> &Proposer {
        &self.every
    }

    /// Scores over the ascending `ids` only.
    pub fn rows(&self, ids: &Array) -> Result<Proposer> {
        let proposer = Proposer {
            head: self.every.head.rows(ids),
            after: self.every.after.rows(ids),
        };
        eval(
            proposer
                .head
                .arrays()
                .into_iter()
                .chain(proposer.after.arrays()),
        )?;
        Ok(proposer)
    }

    /// What `previous` (token ids, `[1]`) adds to the scores of the token after it.
    pub fn bias(&self, proposer: &Proposer, previous: &Array) -> Result<Array> {
        proposer.after.forward(&self.before.lookup(previous)?)
    }
}
