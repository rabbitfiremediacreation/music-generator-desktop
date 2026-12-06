use super::{
    gguf_weights::{plain_peft, Recipe, Weights},
    tensors::invalid,
};
use crate::error::{message, Result};
use serde_json::Value;
use std::path::Path;

#[cfg(all(test, target_os = "macos"))]
mod tests;

pub(super) const PROVIDER: &str = "stable-audio-3";

pub(super) fn published_base(value: &str) -> Option<(&'static str, Option<&'static str>)> {
    match value.strip_prefix("stabilityai/").unwrap_or(value) {
        "stable-audio-3-small-music" | "sa3-sm-music" | "sm-music" => Some((
            "stable-audio-3-small-music",
            Some("8bdfb53c6b0fbc62113cd571fd37373efe15fa14"),
        )),
        "stable-audio-3-medium" | "sa3-medium" | "medium" => Some((
            "stable-audio-3-medium",
            Some("d4d3579395a8ac0df4ab13b5b1d7138ce7290f81"),
        )),
        "stable-audio-3-small-sfx" | "sa3-sm-sfx" | "sm-sfx" => {
            Some(("stable-audio-3-small-sfx", None))
        }
        _ => None,
    }
}

pub(super) fn weights(path: &Path, config: &Value, family: &str) -> Result<Weights> {
    Weights::open(path, |metadata| {
        let native = metadata["lora_config"]
            .as_str()
            .map(serde_json::from_str::<Value>)
            .transpose()?;
        if let Some(native) = native {
            require_base(&native["base_model"], family)?;
            let magnitude = match native["adapter_type"].as_str() {
                Some("lora") => None,
                Some("dora-rows") => Some(".parametrizations.weight.0.magnitude"),
                _ => return Err(invalid()),
            };
            return Ok(Recipe {
                rank: native["rank"].as_u64(),
                alpha: native["alpha"].as_f64(),
                down: ".parametrizations.weight.0.lora_A",
                up: ".parametrizations.weight.0.lora_B",
                magnitude,
                target: native_target,
            });
        }
        require_base(&config["base_model_name_or_path"], family)?;
        let (rank, alpha) = plain_peft(config)?;
        Ok(Recipe {
            rank,
            alpha,
            down: ".lora_A.weight",
            up: ".lora_B.weight",
            magnitude: None,
            target: |stem| dit_target(stem.strip_prefix("base_model.model.")?),
        })
    })
}

fn require_base(base: &Value, family: &str) -> Result<()> {
    if base.as_str().and_then(published_base).map(|(name, _)| name) == Some(family) {
        Ok(())
    } else {
        Err(message("lora_incompatible"))
    }
}

fn native_target(stem: &str) -> Option<String> {
    if stem == "conditioners.seconds_total.embedder.embedding.1" {
        return Some(format!("model_weights/conditioner.{stem}.weight"));
    }
    dit_target(stem.strip_prefix("model.").unwrap_or(stem))
}

fn dit_target(stem: &str) -> Option<String> {
    let (layer, projection) = stem.strip_prefix("transformer.layers.")?.split_once('.')?;
    if layer.parse::<u16>().ok()? >= 256
        || ![
            "cross_attn.to_q",
            "cross_attn.to_kv",
            "cross_attn.to_out",
            "self_attn.to_qkv",
            "self_attn.to_out",
            "ff.ff.0.proj",
            "ff.ff.2",
        ]
        .contains(&projection)
    {
        return None;
    }
    Some(format!("model_weights/model.model.{stem}.weight"))
}
