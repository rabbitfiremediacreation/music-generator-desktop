//! The adapter as PEFT stores it, which is what the app installs and its engine merges.

use crate::{base::Model, model::adapter};
use anyhow::{Context, Result};
use mlx_rs::Array;
use serde_json::{json, Value};
use std::path::Path;

const PREFIX: &str = "base_model.model.";

/// Names of `down` and `up` of every pair, in the order of the tensors and without an end.
fn names() -> impl Iterator<Item = String> {
    adapter::names()
        .flat_map(|name| ["A", "B"].map(|side| format!("{PREFIX}{name}.lora_{side}.weight")))
}

/// Write `tensors` in full precision.
pub fn save(tensors: &[Array], file: &Path) -> Result<()> {
    Ok(Array::save_safetensors(names().zip(tensors), None, file)?)
}

/// The `count` tensors a training saved in `file`.
pub fn load(file: &Path, count: usize) -> Result<Vec<Array>> {
    let mut weights = Array::load_safetensors(file)?;
    let tensors = names().take(count).map(|name| weights.remove(&name));
    let tensors: Option<_> = tensors.collect();
    tensors.context("The saved adapter is incomplete")
}

/// The configuration PEFT writes next to the weights. It names the exact base, on which the app
/// matches the model family.
pub fn config(model: &Model, rank: u32, alpha: u32) -> Value {
    json!({
        "peft_type": "LORA",
        "task_type": "FEATURE_EXTRACTION",
        "base_model_name_or_path": model.repository,
        "revision": model.revision,
        "r": rank,
        "lora_alpha": alpha,
        "target_modules": adapter::PROJECTIONS,
        "lora_dropout": adapter::DROPOUT,
        "bias": "none",
        "fan_in_fan_out": false,
        "use_rslora": false,
        "use_dora": false,
        "inference_mode": true,
    })
}
