use super::tensors;
use crate::{
    catalog::hugging_face::gguf,
    error::{message, Result},
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs::File, io::Read, path::Path};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Stage {
    Ar,
    Nar,
    ArNar,
}

pub(super) fn stage(pairs: &BTreeMap<String, [u64; 2]>) -> Result<Stage> {
    let mut ar = false;
    let mut nar = false;
    for module in pairs.keys() {
        let (_, is_nar) = base_name(module).ok_or_else(|| message("lora_invalid_weights"))?;
        ar |= !is_nar;
        nar |= is_nar;
    }
    match (ar, nar) {
        (true, true) => Ok(Stage::ArNar),
        (true, false) => Ok(Stage::Ar),
        (false, true) => Ok(Stage::Nar),
        _ => Err(message("lora_invalid_weights")),
    }
}

/// Mirror the native YuE2 adapter mapping for LoRA projection pairs.
fn base_name(module: &str) -> Option<(String, bool)> {
    let (module, ar_hint, nar_hint) = if let Some(stripped) = module.strip_prefix("text_encoders.")
    {
        (stripped, true, false)
    } else if let Some(stripped) = module.strip_prefix("diffusion_model.") {
        (stripped, false, true)
    } else {
        (module, false, false)
    };
    let module = module
        .strip_prefix("companion.")
        .or_else(|| module.strip_prefix("io."))
        .unwrap_or(module);
    if matches!(module, "vae2llm" | "llm2vae") {
        return (!ar_hint).then(|| (module.to_owned(), true));
    }
    let rest = module
        .strip_prefix("model.layers.")
        .or_else(|| module.strip_prefix("layers."))?;
    let (layer, site) = rest.split_once('.')?;
    if layer.is_empty() || !layer.bytes().all(|value| value.is_ascii_digit()) {
        return None;
    }
    let nar = nar_hint || site.starts_with("nar_");
    let site = site.strip_prefix("nar_").unwrap_or(site);
    if (nar && ar_hint)
        || !matches!(
            site,
            "self_attn.q_proj"
                | "self_attn.k_proj"
                | "self_attn.v_proj"
                | "self_attn.o_proj"
                | "self_attn.qkv_proj"
                | "mlp.gate_proj"
                | "mlp.up_proj"
                | "mlp.down_proj"
                | "mlp.gate_up_proj"
        )
    {
        return None;
    }
    let prefix = if nar { "nar_" } else { "" };
    Some((format!("model.layers.{layer}.{prefix}{site}"), nar))
}

pub(super) fn verify_dimensions(
    adapter: &Path,
    base: &Path,
    expected: Option<Stage>,
) -> Result<()> {
    let pairs = tensors::load_pairs(adapter, tensors::Format::Yue)?;
    let incompatible = || message("lora_incompatible");
    if Some(stage(&pairs)?) != expected {
        return Err(incompatible());
    }
    let mut header = Vec::new();
    File::open(base)?
        .take(8 * 1024 * 1024)
        .read_to_end(&mut header)?;
    let matrices = gguf::matrix_shapes(&header).ok_or_else(incompatible)?;
    for (module, shape) in pairs {
        let (name, _) = base_name(&module).ok_or_else(incompatible)?;
        if matrix_dimensions(&matrices, &name) != Some(shape) {
            return Err(incompatible());
        }
    }
    Ok(())
}

fn matrix_dimensions(matrices: &BTreeMap<&str, [u64; 2]>, name: &str) -> Option<[u64; 2]> {
    if let Some(shape) = matrices.get(format!("{name}.weight").as_str()) {
        return Some(*shape);
    }
    let (prefix, site) = name.rsplit_once('.')?;
    let sites: &[&str] = match site {
        "qkv_proj" => &["q_proj", "k_proj", "v_proj"],
        "gate_up_proj" => &["gate_proj", "up_proj"],
        _ => return None,
    };
    let mut combined: Option<[u64; 2]> = None;
    for site in sites {
        let [input, output] = *matrices.get(format!("{prefix}.{site}.weight").as_str())?;
        combined = match combined {
            None => Some([input, output]),
            Some([previous_input, total]) if previous_input == input => {
                Some([input, total + output])
            }
            _ => return None,
        };
    }
    combined
}
