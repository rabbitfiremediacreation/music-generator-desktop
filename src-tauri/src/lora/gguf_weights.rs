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

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(super) mod merge;

pub(super) fn checkpoint(selection: &Selection) -> Option<(String, PathBuf)> {
    let file = catalog::required(selection)
        .ok()?
        .into_iter()
        .find(|asset| asset.role == "weights" && asset.file.ends_with(".gguf"))?;
    Some((file.family, PathBuf::from(file.file)))
}

pub(super) fn plain_peft(config: &Value) -> Result<(Option<u64>, Option<f64>)> {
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
    Ok((config["r"].as_u64(), config["lora_alpha"].as_f64()))
}

pub(super) struct Recipe {
    pub rank: Option<u64>,
    pub alpha: Option<f64>,
    pub down: &'static str,
    pub up: &'static str,
    pub magnitude: Option<&'static str>,
    pub target: fn(&str) -> Option<String>,
}

pub(super) struct Layer {
    pub down: Tensor,
    pub up: Tensor,
    #[cfg_attr(not(any(target_os = "macos", target_os = "linux")), allow(dead_code))]
    pub magnitude: Option<Tensor>,
}

pub(super) struct Weights {
    #[cfg_attr(not(any(target_os = "macos", target_os = "linux")), allow(dead_code))]
    pub file: File,
    #[cfg_attr(not(any(target_os = "macos", target_os = "linux")), allow(dead_code))]
    pub start: u64,
    #[cfg_attr(not(any(target_os = "macos", target_os = "linux")), allow(dead_code))]
    pub scaling: f32,
    pub layers: BTreeMap<String, Layer>,
}

impl Weights {
    /// Validate the complete header and every projection before any model weights are written.
    pub fn open(path: &Path, recipe: impl FnOnce(Value) -> Result<Recipe>) -> Result<Self> {
        let (file, mut entries, start, metadata) = read_header(path)?;
        let recipe = recipe(metadata)?;
        let rank = recipe
            .rank
            .filter(|rank| (1..=512).contains(rank))
            .ok_or_else(invalid)?;
        let alpha = recipe
            .alpha
            .filter(|alpha| (0.0..=4096.0).contains(alpha))
            .ok_or_else(invalid)?;
        let mut layers = BTreeMap::new();
        let keys: Vec<_> = entries
            .keys()
            .filter(|key| key.ends_with(recipe.down))
            .cloned()
            .collect();
        for key in keys {
            let stem = key.strip_suffix(recipe.down).ok_or_else(invalid)?;
            let name = (recipe.target)(stem).ok_or_else(invalid)?;
            let down = entries.remove(&key).ok_or_else(invalid)?;
            let up = entries
                .remove(&format!("{stem}{}", recipe.up))
                .ok_or_else(invalid)?;
            let magnitude = recipe
                .magnitude
                .map(|suffix| {
                    entries
                        .remove(&format!("{stem}{suffix}"))
                        .ok_or_else(invalid)
                })
                .transpose()?;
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

pub(super) fn read_header(path: &Path) -> Result<(File, BTreeMap<String, Tensor>, u64, Value)> {
    let file = File::open(path)?;
    let mut prefix = Vec::new();
    (&file)
        .take(tensors::HEADER_LIMIT)
        .read_to_end(&mut prefix)?;
    let (entries, start, metadata) = tensors::header(&prefix, file.metadata()?.len())?;
    Ok((file, entries, start, metadata))
}

impl gguf::Matrix {
    pub(super) fn bytes(&self) -> Option<u64> {
        let [cols, rows] = self.shape;
        match self.storage {
            0 => cols.checked_mul(rows)?.checked_mul(4),
            1 | 30 => cols.checked_mul(rows)?.checked_mul(2),
            2 if cols % 32 == 0 => (cols / 32).checked_mul(rows)?.checked_mul(18),
            8 if cols % 32 == 0 => (cols / 32).checked_mul(rows)?.checked_mul(34),
            _ => None,
        }
    }
}
