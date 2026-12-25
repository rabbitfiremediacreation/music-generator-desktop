//! The matrices a training changes.

use crate::model::lora::{Pair, Pairs};
use anyhow::{Context, Result};
use mlx_rs::{random, Array};
use serde_json::{json, Value};
use std::{collections::BTreeSet, path::Path};

const BASE: &str = "ACE-Music/ACE-Music-V1-Flash";
const PREFIX: &str = "base_model.model.model.language_model.";
/// Left as they are: they steer the memory of a gated delta layer with 16 outputs only.
const UNTRAINED: [&str; 2] = ["linear_attn.in_proj_a", "linear_attn.in_proj_b"];

/// The projection names of an adapter, and what its product is multiplied by.
#[derive(Clone)]
pub struct Layout {
    /// Names like `3.mlp.up_proj`.
    names: Vec<String>,
    rank: i32,
    alpha: i32,
}

impl Layout {
    /// A layout for all trained `projections` and its first matrices: `down` random, `up` zero,
    /// so that the training starts from the unchanged model.
    pub fn start(
        projections: Vec<(String, [i32; 2])>,
        rank: i32,
        alpha: i32,
        seed: u64,
    ) -> Result<(Self, Vec<Array>)> {
        let mut key = random::key(seed)?;
        let (mut names, mut tensors) = (Vec::new(), Vec::new());
        for (name, [output, input]) in projections {
            if UNTRAINED.iter().any(|untrained| name.ends_with(untrained)) {
                continue;
            }
            let (next, drawn) = random::split(&key, 2)?;
            key = next;
            let bound = (input as f32).powf(-0.5);
            let shape = [rank, input];
            tensors.push(random::uniform::<_, f32>(
                -bound,
                bound,
                &shape[..],
                &drawn,
            )?);
            tensors.push(Array::zeros::<f32>(&[output, rank])?);
            names.push(name);
        }
        let layout = Self { names, rank, alpha };
        Ok((layout, tensors))
    }

    /// `tensors` holds `down` and `up` of each projection in the order of the names.
    pub fn pairs(&self, tensors: &[Array]) -> Pairs {
        let factor = self.alpha as f32 / self.rank as f32;
        let pair = |pair: &[Array]| Pair::new(pair[0].clone(), pair[1].clone(), factor);
        let tensors = tensors.chunks(2).map(pair);
        self.names.iter().cloned().zip(tensors).collect()
    }

    fn name(&self, index: usize) -> String {
        let (layer, side) = (&self.names[index / 2], ["A", "B"][index % 2]);
        format!("{PREFIX}layers.{layer}.lora_{side}.weight")
    }

    /// `tensors` under the names PEFT gives them.
    pub fn named(&self, tensors: &[Array]) -> Vec<(String, Array)> {
        let tensors = tensors.iter().enumerate();
        tensors
            .map(|(index, tensor)| (self.name(index), tensor.clone()))
            .collect()
    }

    /// The matrices a training saved in `file`, in the order of the names.
    pub fn load(&self, file: &Path) -> Result<Vec<Array>> {
        let mut weights = Array::load_safetensors(file)?;
        let names = (0..2 * self.names.len()).map(|index| self.name(index));
        names
            .map(|name| weights.remove(&name))
            .collect::<Option<_>>()
            .context("The saved adapter is incomplete")
    }

    /// The configuration PEFT writes next to the weights.
    pub fn config(&self) -> Value {
        let names = self.names.iter();
        let targets: BTreeSet<_> = names.filter_map(|name| name.rsplit('.').next()).collect();
        json!({
            "peft_type": "LORA",
            "task_type": "CAUSAL_LM",
            "base_model_name_or_path": BASE,
            "r": self.rank,
            "lora_alpha": self.alpha,
            "target_modules": targets,
            "lora_dropout": 0.0,
            "bias": "none",
            "fan_in_fan_out": false,
            "use_rslora": false,
            "use_dora": false,
            "inference_mode": true,
        })
    }

    /// The part of one layer, with names like `mlp.up_proj`, and where its tensors are.
    pub fn layer(&self, layer: usize) -> (Self, Vec<usize>) {
        let mut part = Self {
            names: Vec::new(),
            ..*self
        };
        let mut places = Vec::new();
        for (index, name) in self.names.iter().enumerate() {
            match name.split_once('.') {
                Some((number, projection)) if number.parse() == Ok(layer) => {
                    part.names.push(projection.to_owned());
                    places.extend([2 * index, 2 * index + 1]);
                }
                _ => {}
            }
        }
        (part, places)
    }
}
