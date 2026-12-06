use super::gguf_weights::{plain_peft, Recipe, Weights};
use crate::error::{message, Result};
use serde_json::Value;
use std::path::Path;

#[cfg(all(test, target_os = "macos"))]
mod tests;

pub(super) const PROVIDER: &str = "heartmula";

pub(super) fn published_base(value: &str) -> Option<(&'static str, &'static str)> {
    match value {
        "HeartMuLa/HeartMuLa-oss-3B" => Some((
            "heartmula-oss-3b",
            "08d8474addce81ccee5f7d3a67a639bfc1f3bce3",
        )),
        "HeartMuLa/HeartMuLa-oss-3B-happy-new-year" => {
            Some(("heartmula-hny", "41d4faafc5bde6990bf8505daa70840fb3c4a3e7"))
        }
        _ => None,
    }
}

pub(super) fn weights(path: &Path, config: &Value, family: &str) -> Result<Weights> {
    let (base, revision) = config["base_model_name_or_path"]
        .as_str()
        .and_then(published_base)
        .ok_or_else(|| message("lora_incompatible"))?;
    if base != family
        || config["revision"]
            .as_str()
            .is_some_and(|declared| declared != revision)
    {
        return Err(message("lora_incompatible"));
    }
    let (rank, alpha) = plain_peft(config)?;
    Weights::open(path, |_| {
        Ok(Recipe {
            rank,
            alpha,
            down: ".lora_A.weight",
            up: ".lora_B.weight",
            magnitude: None,
            target: attention_projection,
        })
    })
}

/// The community trainer adapts the global backbone's four attention projections.
fn attention_projection(stem: &str) -> Option<String> {
    let stem = stem.strip_prefix("base_model.model.").unwrap_or(stem);
    let (layer, projection) = stem
        .strip_prefix("backbone.layers.")?
        .split_once(".attn.")?;
    if layer.parse::<u8>().ok()? >= 28
        || !matches!(projection, "q_proj" | "k_proj" | "v_proj" | "output_proj")
    {
        return None;
    }
    Some(format!("mula_weights/{stem}.weight"))
}
