//! Adapters for the language model of ACE Music v1 Flash, checked by the rules of its official
//! runtime before an engine starts.
use super::tensors::{self, invalid, Tensor};
use crate::error::{message, Result};
use serde_json::Value;
use std::{collections::BTreeMap, fs::File, io::Read, path::Path};

const LAYERS: usize = 24;
/// Every fourth layer uses full attention, the others gated delta attention.
const ATTENTION_PERIOD: usize = 4;
const LARGEST_SCALE: f64 = 2.0;
const PREFIXES: [&str; 3] = ["model.language_model.", "language_model.model.", "model."];

pub(super) fn ensure_scale(scale: f64) -> Result<()> {
    (scale > 0.0 && scale <= LARGEST_SCALE)
        .then_some(())
        .ok_or_else(|| message("flash_lora_scale"))
}

fn other_model() -> crate::error::Error {
    message("flash_lora_other_model")
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Side {
    Down,
    Up,
}

impl Side {
    fn named(name: &str) -> Option<Self> {
        match name {
            "A" => Some(Self::Down),
            "B" => Some(Self::Up),
            _ => None,
        }
    }
}

/// Split a name such as `base_model.model.model.layers.3.mlp.up_proj.lora_A.weight`.
fn peft_target(key: &str) -> Option<(String, Side)> {
    let (module, side) = key.rsplit_once(".lora_")?;
    let side = side.strip_suffix(".weight").unwrap_or(side);
    let side = side.strip_suffix(".default").unwrap_or(side);
    let module = module.strip_prefix("base_model.model.").unwrap_or(module);
    let module = module.strip_prefix("diffusion_model.").unwrap_or(module);
    let module = PREFIXES
        .iter()
        .find_map(|prefix| module.strip_prefix(prefix))
        .unwrap_or(module);
    Some((module.strip_prefix("layers.")?.into(), Side::named(side)?))
}

/// Split a name such as `3/mlp/up_proj/A`, which may leave out the block.
fn path_target(key: &str) -> Option<(String, Side)> {
    let (module, side) = key.rsplit_once('/')?;
    let module = module.strip_prefix("layers/").unwrap_or(module);
    let (layer, projection) = module.split_once('/')?;
    let projection = projection.replace('/', ".");
    let block = match projection.as_str() {
        name if name.contains('.') => "",
        "gate_proj" | "up_proj" | "down_proj" => "mlp.",
        name if name.starts_with("in_proj") || name == "out_proj" => "linear_attn.",
        _ => "self_attn.",
    };
    Some((format!("{layer}.{block}{projection}"), Side::named(side)?))
}

/// `[output, input]` of a projection such as `3.self_attn.q_proj`, the same in every variant.
fn dimensions(name: &str) -> Option<[u64; 2]> {
    let (layer, projection) = name.split_once('.')?;
    let layer: usize = layer.parse().ok().filter(|layer| *layer < LAYERS)?;
    let attention = (layer + 1).is_multiple_of(ATTENTION_PERIOD);
    Some(match projection {
        "mlp.gate_proj" | "mlp.up_proj" => [6144, 2048],
        "mlp.down_proj" => [2048, 6144],
        "self_attn.q_proj" if attention => [4096, 2048],
        "self_attn.k_proj" | "self_attn.v_proj" if attention => [512, 2048],
        "self_attn.o_proj" if attention => [2048, 2048],
        "linear_attn.in_proj_qkv" if !attention => [6144, 2048],
        "linear_attn.in_proj_z" | "linear_attn.out_proj" if !attention => [2048, 2048],
        "linear_attn.in_proj_a" | "linear_attn.in_proj_b" if !attention => [16, 2048],
        _ => return None,
    })
}

fn is_set(value: &Value) -> bool {
    match value {
        Value::Null | Value::Bool(false) => false,
        Value::Array(values) => !values.is_empty(),
        Value::Object(values) => !values.is_empty(),
        _ => true,
    }
}

/// Only plain LoRA matrices are computed by the engines.
fn ensure_plain(config: &Value, tensors: &BTreeMap<String, Tensor>) -> Result<()> {
    let kind = &config["peft_type"];
    let special = [
        "use_dora",
        "alpha_pattern",
        "fan_in_fan_out",
        "modules_to_save",
    ]
    .iter()
    .any(|name| is_set(&config[name]));
    if special
        || !(kind.is_null() || kind == "LORA")
        || tensors.keys().any(|name| name.contains("lora_magnitude"))
    {
        return Err(message("flash_lora_unsupported"));
    }
    Ok(())
}

/// The base and the part of the model the adapter names for itself.
fn ensure_named_for_flash(config: &Value, metadata: &Value) -> Result<()> {
    let base = [&config["base_model_name_or_path"], &metadata["base_model"]]
        .into_iter()
        .find_map(|value| value.as_str().filter(|value| !value.is_empty()))
        .unwrap_or_default()
        .to_ascii_lowercase();
    let target = metadata["target"].as_str().unwrap_or_default();
    if base.contains("yue2") || base.contains("acestep-v15") || target.eq_ignore_ascii_case("dit") {
        return Err(other_model());
    }
    Ok(())
}

/// Whatever states the adapter's own strength must be a positive number.
fn ensure_factor(config: &Value, metadata: &Value) -> Result<()> {
    let alpha = &config["lora_alpha"];
    let stated = ["alpha", "lora_alpha", "lora_scale"].map(|name| &metadata[name]);
    let positive = |value: Option<f64>| value.is_some_and(|value| value.is_finite() && value > 0.0);
    let usable = (alpha.is_null() || positive(alpha.as_f64()))
        && stated.iter().all(|value| {
            value.is_null() || positive(value.as_str().and_then(|text| text.parse().ok()))
        });
    usable.then_some(()).ok_or_else(invalid)
}

fn ensure_pairs(tensors: &BTreeMap<String, Tensor>) -> Result<()> {
    let mut sides = BTreeMap::new();
    for (key, tensor) in tensors {
        let (name, side) = peft_target(key)
            .or_else(|| path_target(key))
            .ok_or_else(other_model)?;
        let [rows, columns] = tensor.shape.as_slice() else {
            return Err(invalid());
        };
        if sides.insert((name, side), [*rows, *columns]).is_some() {
            return Err(invalid());
        }
    }
    for ((name, side), [rows, columns]) in &sides {
        let [output, input] = dimensions(name).ok_or_else(other_model)?;
        let (other, size, expected) = match side {
            Side::Down => (Side::Up, *columns, input),
            Side::Up => (Side::Down, *rows, output),
        };
        let [other_rows, other_columns] = sides.get(&(name.clone(), other)).ok_or_else(invalid)?;
        let ranks = match side {
            Side::Down => (rows, other_columns),
            Side::Up => (columns, other_rows),
        };
        if ranks.0 != ranks.1 {
            return Err(invalid());
        }
        if size != expected {
            return Err(other_model());
        }
    }
    Ok(())
}

/// Refuse every file the engines could not compute with, before one of them starts.
pub(super) fn verify(weights: &Path, config: &Value) -> Result<()> {
    let file = File::open(weights)?;
    let length = file.metadata()?.len();
    let mut prefix = Vec::new();
    file.take(tensors::HEADER_LIMIT).read_to_end(&mut prefix)?;
    let (tensors, _, metadata) = tensors::header(&prefix, length)?;
    ensure_plain(config, &tensors)?;
    ensure_named_for_flash(config, &metadata)?;
    ensure_factor(config, &metadata)?;
    ensure_pairs(&tensors)
}

#[cfg(test)]
pub(super) mod tests;
