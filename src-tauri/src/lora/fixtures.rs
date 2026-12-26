//! Small stand-ins for adapters and model files. They have the names and shapes the loaders check,
//! but no real weights.
use super::{flash::tests::file, CONFIG, WEIGHTS};
use serde_json::{json, Value};
use std::path::Path;

pub(crate) struct Files {
    pub weights: Vec<u8>,
    pub config: Vec<u8>,
}

impl Files {
    pub fn write(&self, folder: &Path) {
        std::fs::create_dir_all(folder).unwrap();
        std::fs::write(folder.join(WEIGHTS), &self.weights).unwrap();
        std::fs::write(folder.join(CONFIG), &self.config).unwrap();
    }
}

/// What the Stable Audio 3 trainer writes after `step`.
pub(crate) fn stable_audio(step: u32) -> Files {
    let config = json!({"rank": 1, "alpha": 1, "adapter_type": "dora-rows", "step": step,
        "base_model": "sa3-sm-music"});
    let part = |name: &str| {
        format!("transformer.layers.0.self_attn.to_qkv.parametrizations.weight.0.{name}")
    };
    let tensors: [(&str, &[u64]); 3] = [
        (&part("lora_A"), &[1, 4]),
        (&part("lora_B"), &[3, 1]),
        (&part("magnitude"), &[3]),
    ];
    Files {
        weights: file(&tensors, json!({"lora_config": config.to_string()})),
        config: config.to_string().into(),
    }
}

/// What the ACE-Step trainer writes. The step is only here to tell two of them apart.
pub(crate) fn ace_step(step: u32) -> Files {
    ace_step_of("ACE-Music/acestep-v15-sft", "c410d249", step)
}

pub(crate) fn ace_step_xl(step: u32) -> Files {
    ace_step_of("ACE-Music/acestep-v15-xl-sft", "d06de46b", step)
}

fn ace_step_of(model: &str, revision: &str, step: u32) -> Files {
    let module = "base_model.model.layers.0.self_attn.q_proj";
    let config = json!({"peft_type": "LORA", "r": 2, "lora_alpha": 4, "bias": "none",
        "base_model_name_or_path": model, "revision": revision});
    Files {
        weights: file(
            &[
                (&format!("{module}.lora_A.weight"), &[2, 8]),
                (&format!("{module}.lora_B.weight"), &[6, 2]),
            ],
            json!({"step": step.to_string()}),
        ),
        config: config.to_string().into(),
    }
}

/// Install a model of 16 bit matrices with these names and `[input, output]` sizes.
pub(crate) fn install_model(file: &Path, matrices: &[(&str, [u64; 2])]) {
    let mut bytes = b"GGUF".to_vec();
    bytes.extend(3_u32.to_le_bytes());
    bytes.extend((matrices.len() as u64).to_le_bytes());
    bytes.extend(0_u64.to_le_bytes());
    let mut offset = 0_u64;
    for (name, shape) in matrices {
        bytes.extend((name.len() as u64).to_le_bytes());
        bytes.extend(name.as_bytes());
        bytes.extend(2_u32.to_le_bytes());
        shape
            .iter()
            .for_each(|size| bytes.extend(size.to_le_bytes()));
        bytes.extend(1_u32.to_le_bytes());
        bytes.extend(offset.to_le_bytes());
        offset += shape.iter().product::<u64>() * 2;
    }
    bytes.resize(bytes.len() + 32 + offset as usize, 0);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, bytes).unwrap();
}

/// The Stable Audio 3 model that `stable_audio` fits.
pub(crate) fn install_stable_audio(models: &Path) {
    let name = "model_weights/model.model.transformer.layers.0.self_attn.to_qkv.weight";
    install_model(
        &models.join("stable-audio-3-small-music/stable-audio-3-small-music-f16.gguf"),
        &[(name, [4, 3])],
    );
}

/// The adapters in the models folder with their name, model and whether songs can use them.
pub(crate) fn kept(models: &Path) -> Vec<(String, String, bool)> {
    let entries = std::fs::read_dir(models.join(super::MODEL_FOLDER));
    let mut kept: Vec<_> = entries
        .into_iter()
        .flatten()
        .map(|entry| {
            let id = entry.unwrap().file_name().into_string().unwrap();
            let adapter = super::read(models, &id).unwrap();
            let offered = !adapter.is_candidate();
            (adapter.source.repository, adapter.base.unwrap(), offered)
        })
        .collect();
    kept.sort();
    kept
}

/// The names of the adapters that are offered for songs.
pub(crate) fn offered(data: &Path, models: &Path) -> Vec<String> {
    let verifier = crate::verification::ModelVerifier::open(data);
    let adapters = super::installed(models, &verifier);
    let value: Value = serde_json::to_value(adapters).unwrap();
    let names = value.as_array().unwrap().iter();
    names
        .map(|adapter| adapter["source"]["repository"].as_str().unwrap().into())
        .collect()
}
