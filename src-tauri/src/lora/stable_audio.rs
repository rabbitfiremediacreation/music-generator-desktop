use super::tensors::{self, invalid, Tensor};
use crate::{
    catalog::{self, hugging_face::gguf, Selection},
    error::{message, Result},
};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

#[cfg(target_os = "macos")]
pub(super) mod merge;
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

pub(super) fn checkpoint(selection: &Selection) -> Option<(String, PathBuf)> {
    let file = catalog::required(selection)
        .ok()?
        .into_iter()
        .find(|asset| asset.role == "weights" && asset.file.ends_with(".gguf"))?;
    Some((file.family, PathBuf::from(file.file)))
}

pub(super) struct Layer {
    pub down: Tensor,
    pub up: Tensor,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub magnitude: Option<Tensor>,
}

pub(super) struct Weights {
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub file: File,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub start: u64,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub scaling: f32,
    pub layers: BTreeMap<String, Layer>,
}

impl Weights {
    /// Validate the complete header and every projection before any model weights are written.
    pub fn open(path: &Path, config: &Value, family: &str) -> Result<Self> {
        let file = File::open(path)?;
        let mut prefix = Vec::new();
        (&file)
            .take(tensors::HEADER_LIMIT)
            .read_to_end(&mut prefix)?;
        let (mut entries, start, metadata) = tensors::header(&prefix, file.metadata()?.len())?;
        let native = metadata["lora_config"]
            .as_str()
            .map(serde_json::from_str::<Value>)
            .transpose()?;
        let (rank, alpha, dora, style) = if let Some(native) = &native {
            if native["base_model"]
                .as_str()
                .and_then(published_base)
                .map(|(name, _)| name)
                != Some(family)
            {
                return Err(message("lora_incompatible"));
            }
            let dora = match native["adapter_type"].as_str() {
                Some("lora") => false,
                Some("dora-rows") => true,
                _ => return Err(invalid()),
            };
            (
                native["rank"].as_u64(),
                native["alpha"].as_f64(),
                dora,
                KeyStyle::Native,
            )
        } else {
            if config["base_model_name_or_path"]
                .as_str()
                .and_then(published_base)
                .map(|(name, _)| name)
                != Some(family)
            {
                return Err(message("lora_incompatible"));
            }
            if config["peft_type"] != "LORA"
                || config["bias"].as_str().is_some_and(|bias| bias != "none")
                || [
                    "use_dora",
                    "use_rslora",
                    "fan_in_fan_out",
                    "lora_bias",
                    "use_qalora",
                ]
                .iter()
                .any(|flag| config[flag] == true)
                || ["alpha_pattern", "rank_pattern"].iter().any(|key| {
                    config[key]
                        .as_object()
                        .is_some_and(|pattern| !pattern.is_empty())
                })
            {
                return Err(invalid());
            }
            (
                config["r"].as_u64(),
                config["lora_alpha"].as_f64(),
                false,
                KeyStyle::Peft,
            )
        };
        let rank = rank
            .filter(|rank| (1..=512).contains(rank))
            .ok_or_else(invalid)?;
        let alpha = alpha
            .filter(|alpha| (0.0..=4096.0).contains(alpha))
            .ok_or_else(invalid)?;
        let mut layers = BTreeMap::new();
        let keys: Vec<_> = entries
            .keys()
            .filter(|key| key.ends_with(style.down()))
            .cloned()
            .collect();
        for key in keys {
            let stem = key.strip_suffix(style.down()).ok_or_else(invalid)?;
            let name = style.target(stem).ok_or_else(invalid)?;
            let down = entries.remove(&key).ok_or_else(invalid)?;
            let up = entries
                .remove(&format!("{stem}{}", style.up()))
                .ok_or_else(invalid)?;
            let magnitude = if dora {
                Some(
                    entries
                        .remove(&format!("{stem}.parametrizations.weight.0.magnitude"))
                        .ok_or_else(invalid)?,
                )
            } else {
                None
            };
            let ([down_rank, _], [output, up_rank]) = (down.shape.as_slice(), up.shape.as_slice())
            else {
                return Err(invalid());
            };
            if *down_rank != rank
                || *up_rank != rank
                || magnitude
                    .as_ref()
                    .is_some_and(|tensor| tensor.shape != [*output])
                || layers
                    .insert(
                        name,
                        Layer {
                            down,
                            up,
                            magnitude,
                        },
                    )
                    .is_some()
            {
                return Err(invalid());
            }
        }
        if !entries.is_empty() || layers.is_empty() {
            return Err(invalid());
        }
        Ok(Self {
            file,
            start,
            scaling: (alpha / rank as f64) as f32,
            layers,
        })
    }

    pub fn bind(&self, base: &File) -> Result<BTreeMap<String, gguf::Matrix>> {
        let mut prefix = Vec::new();
        base.take(64 * 1024 * 1024).read_to_end(&mut prefix)?;
        let mut matrices =
            gguf::package_matrices(&prefix).ok_or_else(|| message("lora_incompatible"))?;
        let length = base.metadata()?.len();
        self.layers
            .iter()
            .map(|(name, layer)| {
                let [_, input] = layer.down.shape[..] else {
                    return Err(invalid());
                };
                let [output, _] = layer.up.shape[..] else {
                    return Err(invalid());
                };
                let matrix = matrices
                    .remove(name.as_str())
                    .ok_or_else(|| message("lora_incompatible"))?;
                if matrix.shape != [input, output]
                    || !matrix
                        .bytes()
                        .and_then(|bytes| matrix.offset.checked_add(bytes))
                        .is_some_and(|end| end <= length)
                {
                    return Err(message("lora_incompatible"));
                }
                Ok((name.clone(), matrix))
            })
            .collect()
    }
}

impl gguf::Matrix {
    pub(super) fn bytes(&self) -> Option<u64> {
        let [cols, rows] = self.shape;
        match self.storage {
            0 => cols.checked_mul(rows)?.checked_mul(4),
            1 | 30 => cols.checked_mul(rows)?.checked_mul(2),
            8 if cols % 32 == 0 => (cols / 32).checked_mul(rows)?.checked_mul(34),
            _ => None,
        }
    }
}

enum KeyStyle {
    Peft,
    Native,
}

impl KeyStyle {
    fn down(&self) -> &'static str {
        match self {
            Self::Peft => ".lora_A.weight",
            Self::Native => ".parametrizations.weight.0.lora_A",
        }
    }

    fn up(&self) -> &'static str {
        match self {
            Self::Peft => ".lora_B.weight",
            Self::Native => ".parametrizations.weight.0.lora_B",
        }
    }

    fn target(&self, stem: &str) -> Option<String> {
        let stem = match self {
            Self::Peft => stem.strip_prefix("base_model.model.")?,
            Self::Native => stem.strip_prefix("model.").unwrap_or(stem),
        };
        if matches!(self, Self::Native) && stem == "conditioners.seconds_total.embedder.embedding.1"
        {
            return Some(format!("model_weights/conditioner.{stem}.weight"));
        }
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
}
