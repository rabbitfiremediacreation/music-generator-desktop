use super::{
    gguf_weights::{self, Layer, Recipe, Weights},
    tensors::{self, invalid, Tensor},
};
use crate::error::{message, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
mod tests;

pub(super) const PROVIDER: &str = "minimax-music3";
pub(super) const FAMILY: &str = "MiniMax-Music3";
pub(super) const BASE_REPOSITORY: &str = "MiniMaxAI/MiniMax-Music3";
pub(super) const BASE_REVISION: &str = "1b525ccb685ae809f33027c51c351eeb5833cf72";
pub(super) const MODEL_DIRECTORY: &str = "MiniMax-Music3-GGUF";

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Stage {
    Lm,
    Dit,
}

impl Stage {
    pub fn file(self) -> &'static str {
        match self {
            Self::Lm => "language_model_q4_0.gguf",
            Self::Dit => "transformer_q4_0.gguf",
        }
    }
}

pub(crate) async fn model(
    data: &Path,
    models: &Path,
    selection: &crate::catalog::Selection,
    params: &Value,
    cancel: &tokio_util::sync::CancellationToken,
) -> Result<Option<tempfile::TempDir>> {
    let Some((adapter, requested)) = super::saved(data, models, selection, params)? else {
        return Ok(None);
    };
    if requested.scale == 0.0 {
        return Ok(None);
    }
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        let stage = adapter.minimax_stage.ok_or_else(invalid)?;
        let models = models.to_owned();
        let data = data.to_owned();
        let files = crate::catalog::required(selection)?;
        let cancel = cancel.clone();
        let result = tokio::task::spawn_blocking(move || {
            let folder = models.join(super::MODEL_FOLDER).join(&adapter.id);
            let config = serde_json::from_slice(&std::fs::read(folder.join(super::CONFIG))?)?;
            let weights = weights(&folder.join(super::WEIGHTS), &config, stage)?;
            let package = models.join(MODEL_DIRECTORY);
            let base = package.join(stage.file());
            let (scratch, _) =
                gguf_weights::merge::apply(&base, &data, weights, requested.scale as f32, &cancel)?;
            for file in files {
                let relative = Path::new(&file.file)
                    .strip_prefix(MODEL_DIRECTORY)
                    .map_err(|_| invalid())?;
                if relative == Path::new(stage.file()) {
                    continue;
                }
                let target = scratch.path().join(relative);
                std::fs::create_dir_all(target.parent().ok_or_else(invalid)?)?;
                std::os::unix::fs::symlink(package.join(relative), target)?;
            }
            Ok::<_, crate::error::Error>(scratch)
        })
        .await
        .map_err(|error| message(error.to_string()))??;
        Ok(Some(result))
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _ = (adapter, cancel);
        Err(message("lora_incompatible"))
    }
}

pub(in crate::lora) fn stage(prefix: &[u8], length: u64) -> Result<(Stage, Value)> {
    let (entries, _, metadata) = tensors::header(prefix, length)?;
    if entries
        .keys()
        .all(|key| key.starts_with("language_model.model.layers."))
    {
        return Ok((Stage::Lm, metadata));
    }
    if entries
        .keys()
        .all(|key| key.starts_with("diffusion_model.diffusion_transformer.transformer.layers."))
    {
        return Ok((Stage::Dit, metadata));
    }
    Err(invalid())
}

pub(super) fn weights(path: &Path, config: &Value, stage: Stage) -> Result<Weights> {
    if config["base_model_name_or_path"] != BASE_REPOSITORY || config["revision"] != BASE_REVISION {
        return Err(message("lora_incompatible"));
    }
    let (rank, alpha) = gguf_weights::plain_peft(config)?;
    match stage {
        Stage::Lm => Weights::open(path, |_| {
            Ok(Recipe {
                rank,
                alpha,
                down: ".lora_A.weight",
                up: ".lora_B.weight",
                magnitude: None,
                target: lm_target,
            })
        }),
        Stage::Dit => dit_weights(path, rank, alpha),
    }
}

fn lm_target(stem: &str) -> Option<String> {
    let stem = stem.strip_prefix("language_model.")?;
    let (layer, projection) = stem.strip_prefix("model.layers.")?.split_once('.')?;
    if layer.parse::<u8>().ok()? >= 36
        || !matches!(
            projection,
            "self_attn.q_proj"
                | "self_attn.k_proj"
                | "self_attn.v_proj"
                | "self_attn.o_proj"
                | "mlp.gate_proj"
                | "mlp.up_proj"
                | "mlp.down_proj"
        )
    {
        return None;
    }
    Some(format!("{stem}.weight"))
}

fn dit_weights(path: &Path, rank: Option<u64>, alpha: Option<f64>) -> Result<Weights> {
    let (mut file, mut entries, start, _) = gguf_weights::read_header(path)?;
    let rank = rank
        .filter(|rank| (1..=512).contains(rank))
        .ok_or_else(invalid)?;
    let alpha = alpha
        .filter(|alpha| (0.0..=4096.0).contains(alpha))
        .ok_or_else(invalid)? as f32;
    let mut layers = BTreeMap::new();
    let keys: Vec<_> = entries
        .keys()
        .filter(|key| key.ends_with(".lora_down.weight"))
        .cloned()
        .collect();
    for key in keys {
        let stem = key.strip_suffix(".lora_down.weight").ok_or_else(invalid)?;
        let down = entries.remove(&key).ok_or_else(invalid)?;
        let up = entries
            .remove(&format!("{stem}.lora_up.weight"))
            .ok_or_else(invalid)?;
        let scale = entries
            .remove(&format!("{stem}.alpha"))
            .ok_or_else(invalid)?;
        if down.shape.first() != Some(&rank)
            || up.shape.get(1) != Some(&rank)
            || read_alpha(&mut file, start, &scale)? != alpha
        {
            return Err(invalid());
        }
        let stem = stem
            .strip_prefix("diffusion_model.diffusion_transformer.transformer.layers.")
            .ok_or_else(invalid)?;
        let (index, projection) = stem.split_once('.').ok_or_else(invalid)?;
        let index = index
            .parse::<u8>()
            .ok()
            .filter(|index| *index < 36)
            .ok_or_else(invalid)?;
        let prefix = format!("transformer_blocks.{index}");
        if projection == "self_attn.to_qkv" {
            for (position, name) in ["attn.to_q", "attn.to_k", "attn.to_v"]
                .into_iter()
                .enumerate()
            {
                let part = qkv_rows(&up, position as u64)?;
                insert_layer(
                    &mut layers,
                    format!("{prefix}.{name}.weight"),
                    down.clone(),
                    part,
                )?;
            }
        } else {
            let name = match projection {
                "ff.ff.0.proj" => "ff_in",
                "ff.ff.2" => "ff_out",
                "self_attn.to_out" => "attn.to_out.0",
                _ => return Err(invalid()),
            };
            insert_layer(&mut layers, format!("{prefix}.{name}.weight"), down, up)?;
        }
    }
    if layers.is_empty() || !entries.is_empty() {
        return Err(invalid());
    }
    Ok(Weights {
        file,
        start,
        layers,
        scaling: alpha / rank as f32,
    })
}

fn read_alpha(file: &mut File, start: u64, scale: &Tensor) -> Result<f32> {
    if scale.dtype != "F32" || !scale.shape.is_empty() {
        return Err(invalid());
    }
    file.seek(SeekFrom::Start(start + scale.data_offsets[0]))?;
    let mut bytes = [0; 4];
    file.read_exact(&mut bytes)?;
    Ok(f32::from_le_bytes(bytes))
}

fn qkv_rows(up: &Tensor, position: u64) -> Result<Tensor> {
    let [rows, rank] = up.shape[..] else {
        return Err(invalid());
    };
    if rows % 3 != 0 {
        return Err(invalid());
    }
    let size = (up.data_offsets[1] - up.data_offsets[0]) / 3;
    let offset = up.data_offsets[0] + position * size;
    Ok(Tensor {
        dtype: up.dtype.clone(),
        shape: vec![rows / 3, rank],
        data_offsets: [offset, offset + size],
    })
}

fn insert_layer(
    layers: &mut BTreeMap<String, Layer>,
    name: String,
    down: Tensor,
    up: Tensor,
) -> Result<()> {
    if down.shape.len() != 2
        || up.shape.len() != 2
        || layers
            .insert(
                name,
                Layer {
                    down,
                    up,
                    magnitude: None,
                },
            )
            .is_some()
    {
        return Err(invalid());
    }
    Ok(())
}
