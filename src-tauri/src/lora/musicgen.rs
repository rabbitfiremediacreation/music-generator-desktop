use super::tensors::{self, Format};
use crate::error::{message, Result};
use std::path::Path;

pub(super) const BASE_REVISION: &str = "4c8334b02c6ec4e8664a91979669a501ec497792";

pub(super) fn verify_dimensions(adapter: &Path) -> Result<()> {
    for (name, dimensions) in tensors::load_pairs(adapter, Format::MusicGen)? {
        if checkpoint_dimensions(&name) != Some(dimensions) {
            return Err(message("lora_incompatible"));
        }
    }
    Ok(())
}

/// Shapes of PEFT projections mapped to the pinned MusicGen Small AudioCraft checkpoint.
fn checkpoint_dimensions(name: &str) -> Option<[u64; 2]> {
    let name = name.strip_prefix("base_model.model.")?;
    if name == "enc_to_dec_proj" {
        return Some([768, 1024]);
    }
    if let Some(head) = name.strip_prefix("decoder.lm_heads.") {
        return (head.parse::<u8>().ok()? < 4).then_some([1024, 2048]);
    }
    let name = name.strip_prefix("decoder.model.decoder.")?;
    if let Some(embedding) = name.strip_prefix("embed_tokens.") {
        return (embedding.parse::<u8>().ok()? < 4).then_some([1024, 2049]);
    }
    let (layer, projection) = name.strip_prefix("layers.")?.split_once('.')?;
    if layer.parse::<u8>().ok()? >= 24 {
        return None;
    }
    match projection {
        "fc1" => Some([1024, 4096]),
        "fc2" => Some([4096, 1024]),
        _ => {
            let (attention, projection) = projection.split_once('.')?;
            (matches!(attention, "self_attn" | "encoder_attn")
                && matches!(projection, "q_proj" | "k_proj" | "v_proj" | "out_proj"))
            .then_some([1024, 1024])
        }
    }
}
