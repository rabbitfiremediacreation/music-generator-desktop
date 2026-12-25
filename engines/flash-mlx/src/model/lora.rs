//! One LoRA adapter for the language model, read the way the official runtime reads it.
//!
//! The draft model stays as it is, also in the official runtime: it only proposes tokens, and
//! the adapted language model decides which of them stay.

use anyhow::{ensure, Context, Result};
use mlx_rs::{ops, Array, Dtype};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    sync::LazyLock,
};

/// Only next to weights of this name does `adapter_config.json` belong to the adapter.
const PEFT_WEIGHTS: &str = "adapter_model.safetensors";
const CONFIG: &str = "adapter_config.json";

/// Strengths the official runtime accepts.
fn is_strength(scale: f32) -> bool {
    scale > 0.0 && scale <= 2.0
}

/// Tells one adapter at one strength from another. The service reports it and songs keep it.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Identity {
    /// Over the weights and their configuration: another alpha changes the music as well.
    pub sha256: String,
    pub scale: f32,
}

/// The adapter file the service was started with.
#[derive(Clone)]
pub struct Source {
    file: PathBuf,
    pub identity: Identity,
}

/// The two matrices of one projection and what their product is multiplied by.
pub struct Pair {
    down: Array,
    up: Array,
    factor: f32,
}

/// A pair that is computed next to a weight, with the factor already in `up`.
#[derive(Clone)]
pub struct Branch {
    down: Array,
    up: Array,
}

/// The pairs of an adapter by projection, such as `3.self_attn.q_proj`.
pub type Pairs = BTreeMap<String, Pair>;

fn configuration(file: &Path) -> Result<Vec<u8>> {
    let config = file.with_file_name(CONFIG);
    match file.ends_with(PEFT_WEIGHTS) && config.is_file() {
        true => Ok(std::fs::read(config)?),
        false => Ok(Vec::new()),
    }
}

fn checksum(file: &Path) -> Result<String> {
    let mut hash = Sha256::new();
    std::io::copy(&mut std::fs::File::open(file)?, &mut hash)?;
    hash.update(configuration(file)?);
    Ok(format!("{:x}", hash.finalize()))
}

impl Source {
    pub fn open(file: PathBuf, scale: f32) -> Result<Self> {
        ensure!(
            is_strength(scale),
            "LoRA strength must be above 0 and at most 2"
        );
        let sha256 = checksum(&file).context("The LoRA file cannot be read")?;
        Ok(Self {
            file,
            identity: Identity { sha256, scale },
        })
    }

    /// Read the adapter. The file must still be the one the service was started with.
    pub fn load(&self) -> Result<Pairs> {
        ensure!(
            checksum(&self.file)? == self.identity.sha256,
            "The LoRA changed on disk"
        );
        let config = match configuration(&self.file)?.as_slice() {
            [] => Value::Null,
            bytes => serde_json::from_slice(bytes)?,
        };
        let (tensors, metadata) = Array::load_safetensors_with_metadata(&self.file)?;
        pairs(tensors, &config, &metadata, self.identity.scale)
    }
}

static PEFT_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"^(?:base_model\.model\.)?(?:diffusion_model\.)?",
        r"(?:(?:model\.language_model|language_model\.model|model)\.)?",
        r"layers\.(\d+\.(?:mlp|linear_attn|self_attn)\.\w+)\.lora_([AB])(?:\.default)?(?:\.weight)?$",
    ))
    .expect("a valid pattern")
});

static PATH_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:layers/)?(\d+)/(?:(mlp|linear_attn|self_attn)[/.])?(\w+)/([AB])$")
        .expect("a valid pattern")
});

/// The projection and the side (`A` or `B`) behind a tensor name, in either of the two forms
/// the official runtime knows: PEFT's, and `3/mlp/up_proj/A` with or without the block.
fn target(key: &str) -> Option<(String, String)> {
    if let Some(found) = PEFT_NAME.captures(key) {
        return Some((found[1].to_owned(), found[2].to_owned()));
    }
    let found = PATH_NAME.captures(key)?;
    let projection = &found[3];
    let block = found
        .get(2)
        .map_or_else(|| block_of(projection), |block| block.as_str());
    Some((
        format!("{}.{block}.{projection}", &found[1]),
        found[4].to_owned(),
    ))
}

/// The part of a layer that has this projection.
fn block_of(projection: &str) -> &'static str {
    match projection {
        "gate_proj" | "up_proj" | "down_proj" => "mlp",
        "out_proj" => "linear_attn",
        _ if projection.starts_with("in_proj") => "linear_attn",
        _ => "self_attn",
    }
}

/// What the adapter's own alpha makes of its matrices before the strength is applied. As in the
/// official runtime, an alpha the configuration sets to `null` also hides the one in the file.
fn multiplier(config: &Value, metadata: &HashMap<String, String>, rank: i32) -> Result<f32> {
    let stated = |name: &str| metadata.get(name).map(|text| text.parse::<f32>());
    let alpha = match config.get("lora_alpha") {
        Some(Value::Null) => None,
        Some(alpha) => Some(alpha.as_f64().context("The LoRA has no usable alpha")? as f32),
        None => stated("alpha").or(stated("lora_alpha")).transpose()?,
    };
    let rank = rank as f32;
    let factor = match alpha {
        Some(alpha) if config["use_rslora"] == true => alpha / rank.sqrt(),
        Some(alpha) => alpha / rank,
        None => stated("lora_scale").transpose()?.unwrap_or(1.0),
    };
    ensure!(
        factor.is_finite() && factor > 0.0,
        "The LoRA has no usable alpha"
    );
    Ok(factor)
}

/// Sort the tensors into complete pairs. Anything that is not part of one is refused.
fn pairs(
    tensors: HashMap<String, Array>,
    config: &Value,
    metadata: &HashMap<String, String>,
    scale: f32,
) -> Result<Pairs> {
    let mut sides = BTreeMap::new();
    for (key, tensor) in tensors {
        let (name, side) =
            target(&key).with_context(|| format!("The LoRA has an unsupported tensor {key}"))?;
        ensure!(
            tensor.ndim() == 2 && tensor.is_finite()?.all(None)?.item_exact::<bool>(),
            "The LoRA tensor {key} is not a finite matrix"
        );
        let slot = sides.entry(name).or_insert_with(BTreeMap::new);
        ensure!(
            slot.insert(side, tensor).is_none(),
            "The LoRA names {key} twice"
        );
    }
    ensure!(!sides.is_empty(), "The LoRA is empty");
    let complete = sides.into_iter().map(|(name, mut slot)| {
        let (Some(down), Some(up)) = (slot.remove("A"), slot.remove("B")) else {
            anyhow::bail!("The LoRA has only one matrix for {name}");
        };
        let rank = down.dim(0);
        ensure!(
            rank == up.dim(1),
            "The LoRA matrices for {name} do not fit together"
        );
        let factor = multiplier(config, metadata, rank)? * scale;
        Ok((name, Pair { down, up, factor }))
    });
    complete.collect()
}

impl Pair {
    pub fn new(down: Array, up: Array, factor: f32) -> Self {
        Self { down, up, factor }
    }

    /// `[output, input]`, the shape of the weight this pair changes.
    pub fn shape(&self) -> [i32; 2] {
        [self.up.dim(0), self.down.dim(1)]
    }

    /// `weight` with the pair worked in. Computed at full precision and rounded only once, to
    /// the precision of `weight`, as in the official runtime.
    pub fn merged(&self, weight: &Array) -> Result<Array> {
        let full = |array: &Array| array.as_dtype(Dtype::Float32);
        let change = full(&self.up)?.matmul(full(&self.down)?)? * Array::from_f32(self.factor);
        let merged = ops::add(full(weight)?, change)?;
        Ok(merged.as_dtype(weight.dtype())?)
    }

    /// The pair for a quantized weight computed at `dtype`. The factor is first rounded to the
    /// precision of the adapter, as in the official runtime.
    pub fn beside(&self, dtype: Dtype) -> Result<Branch> {
        let factor = Array::from_f32(self.factor).as_dtype(self.up.dtype())?;
        Ok(Branch {
            down: self.down.as_dtype(dtype)?,
            up: (&self.up * factor).as_dtype(dtype)?,
        })
    }
}

impl Branch {
    /// What the pair adds to the output for `x`.
    pub fn forward(&self, x: &Array) -> Result<Array> {
        Ok(x.matmul(self.down.t())?.matmul(self.up.t())?)
    }

    pub fn arrays(&self) -> [&Array; 2] {
        [&self.down, &self.up]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A pair of rank 2 for a weight of 3 outputs and 2 inputs.
    fn tensors(prefix: &str) -> HashMap<String, Array> {
        HashMap::from([
            (
                format!("{prefix}.lora_A.weight"),
                Array::from_slice(&[1.0_f32, 0.0, 0.0, 1.0], &[2, 2]),
            ),
            (
                format!("{prefix}.lora_B.weight"),
                Array::from_slice(&[1.0_f32, 2.0, 3.0, 4.0, 5.0, 6.0], &[3, 2]),
            ),
        ])
    }

    fn values(array: &Array) -> Vec<f32> {
        array.eval().unwrap();
        array.as_slice::<f32>().to_vec()
    }

    #[test]
    fn projections_are_found_in_every_known_form() {
        let found = |key: &str| target(key).map(|(name, side)| format!("{name} {side}"));
        for (key, expected) in [
            (
                "base_model.model.model.language_model.layers.3.self_attn.q_proj.lora_A.weight",
                "3.self_attn.q_proj A",
            ),
            (
                "model.layers.0.linear_attn.in_proj_qkv.lora_B.default.weight",
                "0.linear_attn.in_proj_qkv B",
            ),
            ("layers.12.mlp.up_proj.lora_A", "12.mlp.up_proj A"),
            ("layers/7/mlp/down_proj/B", "7.mlp.down_proj B"),
            ("7/in_proj_z/A", "7.linear_attn.in_proj_z A"),
            ("7/gate_proj/A", "7.mlp.gate_proj A"),
            ("3/v_proj/B", "3.self_attn.v_proj B"),
        ] {
            assert_eq!(found(key).as_deref(), Some(expected), "{key}");
        }
        for key in [
            "decoder.layers.0.self_attn.q_proj.lora_A.weight",
            "model.layers.0.mlp.up_proj.lora_magnitude_vector",
            "model.layers.0.mlp.up_proj.weight",
            "model.embed_tokens.lora_A.weight",
            "transformer_blocks.0.attn.to_q.lora_A.weight",
        ] {
            assert_eq!(found(key), None, "{key}");
        }
    }

    #[test]
    fn alpha_rank_and_strength_decide_how_much_is_added() {
        let none = HashMap::new();
        let stated = |name: &str, value: &str| HashMap::from([(name.to_owned(), value.to_owned())]);
        let config = json!({"lora_alpha": 8});
        assert_eq!(multiplier(&config, &none, 4).unwrap(), 2.0);
        let config = json!({"lora_alpha": 8, "use_rslora": true});
        assert_eq!(multiplier(&config, &none, 4).unwrap(), 4.0);
        for (metadata, expected) in [
            (none.clone(), 1.0),
            (stated("alpha", "2"), 0.5),
            (stated("lora_alpha", "16"), 4.0),
            (stated("lora_scale", "0.25"), 0.25),
        ] {
            assert_eq!(multiplier(&Value::Null, &metadata, 4).unwrap(), expected);
        }
        let hidden = json!({"lora_alpha": null});
        assert_eq!(multiplier(&hidden, &stated("alpha", "2"), 4).unwrap(), 1.0);
        let metadata = [stated("alpha", "2"), stated("lora_scale", "0.25")];
        let metadata = metadata.into_iter().flatten().collect();
        assert_eq!(multiplier(&hidden, &metadata, 4).unwrap(), 0.25);
        assert!(multiplier(&json!({"lora_alpha": "much"}), &none, 4).is_err());
        assert!(multiplier(&Value::Null, &stated("alpha", "0"), 4).is_err());
        assert!(multiplier(&Value::Null, &stated("alpha", "much"), 4).is_err());
    }

    #[test]
    fn a_pair_changes_the_output_the_same_way_beside_and_inside_a_weight() {
        let mut found = pairs(
            tensors("layers.3.mlp.up_proj"),
            &json!({"lora_alpha": 4}),
            &HashMap::new(),
            0.5,
        )
        .unwrap();
        let pair = found.remove("3.mlp.up_proj").unwrap();
        assert_eq!(pair.shape(), [3, 2]);
        let beside = pair.beside(Dtype::Float32).unwrap();
        let x = Array::from_slice(&[1.0_f32, 10.0], &[1, 2]);
        assert_eq!(values(&beside.forward(&x).unwrap()), [21.0, 43.0, 65.0]);
        let weight = Array::from_slice(&[1.0_f32; 6], &[3, 2]);
        let merged = pair.merged(&weight).unwrap();
        let output = x.matmul(merged.t()).unwrap();
        assert_eq!(values(&output), [32.0, 54.0, 76.0]);
    }

    /// 0.7 is 0.69921875 at the precision of these matrices.
    #[test]
    fn only_a_quantized_weight_gets_the_factor_at_the_precision_of_the_adapter() {
        let one = || {
            Array::from_slice(&[1.0_f32], &[1, 1])
                .as_dtype(Dtype::Bfloat16)
                .unwrap()
        };
        let pair = Pair {
            down: one(),
            up: one(),
            factor: 0.7,
        };
        let weight = Array::from_slice(&[0.0_f32], &[1, 1]);
        assert_eq!(values(&pair.merged(&weight).unwrap()), [0.7]);
        let x = Array::from_slice(&[1.0_f32], &[1, 1]);
        let beside = pair.beside(Dtype::Float32).unwrap();
        assert_eq!(values(&beside.forward(&x).unwrap()), [0.699_218_75]);
    }

    #[test]
    fn incomplete_and_damaged_adapters_are_refused() {
        let read = |tensors| pairs(tensors, &Value::Null, &HashMap::new(), 1.0);
        assert!(read(HashMap::new()).is_err());
        let name = "layers.3.mlp.up_proj";
        let mut half = tensors(name);
        half.remove(&format!("{name}.lora_A.weight"));
        assert!(read(half).is_err());
        let mut damaged = tensors(name);
        damaged.insert(
            format!("{name}.lora_A.weight"),
            Array::from_slice(&[f32::NAN, 0.0, 0.0, 1.0], &[2, 2]),
        );
        assert!(read(damaged).is_err());
        let mut uneven = tensors(name);
        uneven.insert(
            format!("{name}.lora_A.weight"),
            Array::from_slice(&[1.0_f32, 0.0], &[1, 2]),
        );
        assert!(read(uneven).is_err());
    }

    #[test]
    fn the_identity_covers_weights_configuration_and_strength() {
        let folder = std::env::temp_dir().join(format!("flash-lora-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let file = folder.join(PEFT_WEIGHTS);
        Array::save_safetensors(&tensors("layers.3.mlp.up_proj"), None, &file).unwrap();
        let plain = Source::open(file.clone(), 1.0).unwrap();
        assert_eq!(plain.load().unwrap().len(), 1);
        std::fs::write(folder.join(CONFIG), r#"{"lora_alpha": 4}"#).unwrap();
        assert!(plain.load().is_err(), "the configuration appeared later");
        let configured = Source::open(file.clone(), 1.0).unwrap();
        assert_ne!(configured.identity, plain.identity);
        for strength in [0.0, 2.1, f32::NAN] {
            assert!(Source::open(file.clone(), strength).is_err());
        }
        std::fs::remove_dir_all(folder).unwrap();
    }
}
