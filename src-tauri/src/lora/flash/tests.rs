use super::*;
use serde_json::json;

/// A safetensors file with zeros, so tests need no weights of a real model.
pub(in crate::lora) fn file(tensors: &[(&str, &[u64])], metadata: Value) -> Vec<u8> {
    let mut header = serde_json::Map::new();
    if !metadata.is_null() {
        header.insert("__metadata__".into(), metadata);
    }
    let mut end = 0;
    for (name, shape) in tensors {
        let start = end;
        end += shape.iter().product::<u64>() * 4;
        header.insert(
            (*name).into(),
            json!({"dtype": "F32", "shape": shape, "data_offsets": [start, end]}),
        );
    }
    let header = serde_json::to_vec(&header).unwrap();
    let mut bytes = (header.len() as u64).to_le_bytes().to_vec();
    bytes.extend(header);
    bytes.resize(bytes.len() + end as usize, 0);
    bytes
}

const DOWN: &str = "base_model.model.model.language_model.layers.3.self_attn.k_proj.lora_A.weight";
const UP: &str = "base_model.model.model.language_model.layers.3.self_attn.k_proj.lora_B.weight";

/// One pair of rank 2 for the smallest attention projection.
pub(in crate::lora) fn pair(metadata: Value) -> Vec<u8> {
    file(&[(DOWN, &[2, 2048]), (UP, &[512, 2])], metadata)
}

fn check(bytes: &[u8], config: Value) -> std::result::Result<(), String> {
    let folder = tempfile::tempdir().unwrap();
    let weights = folder.path().join("lora.safetensors");
    std::fs::write(&weights, bytes).unwrap();
    verify(&weights, &config).map_err(|error| error.to_string())
}

#[test]
fn every_name_form_of_the_official_runtime_is_accepted() {
    for (down, up, output) in [
        (DOWN, UP, 512),
        (
            "layers.0.linear_attn.in_proj_a.lora_A.default.weight",
            "layers.0.linear_attn.in_proj_a.lora_B.default.weight",
            16,
        ),
        (
            "model.layers.7.self_attn.q_proj.lora_A",
            "model.layers.7.self_attn.q_proj.lora_B",
            4096,
        ),
        (
            "layers/3/self_attn/v_proj/A",
            "layers/3/self_attn/v_proj/B",
            512,
        ),
        ("5/in_proj_b/A", "5/in_proj_b/B", 16),
        ("23/o_proj/A", "23/o_proj/B", 2048),
    ] {
        let bytes = file(&[(down, &[2, 2048]), (up, &[output, 2])], Value::Null);
        assert_eq!(check(&bytes, json!({"lora_alpha": 4})), Ok(()), "{down}");
    }
}

#[test]
fn only_plain_lora_matrices_are_accepted() {
    let plain = json!({"peft_type": "LORA", "lora_alpha": 16, "use_dora": false, "alpha_pattern": {},
        "fan_in_fan_out": false, "modules_to_save": null, "base_model_name_or_path": "/my/flash"});
    assert_eq!(check(&pair(Value::Null), plain.clone()), Ok(()));
    for (name, value) in [
        ("peft_type", json!("LOHA")),
        ("use_dora", json!(true)),
        ("alpha_pattern", json!({"q_proj": 8})),
        ("fan_in_fan_out", json!(true)),
        ("modules_to_save", json!(["lm_head"])),
    ] {
        let mut config = plain.clone();
        config[name] = value;
        assert_eq!(
            check(&pair(Value::Null), config),
            Err("flash_lora_unsupported".into()),
            "{name}"
        );
    }
    let magnitude = DOWN.replace("lora_A.weight", "lora_magnitude_vector");
    let dora = file(
        &[(DOWN, &[2, 2048]), (UP, &[512, 2]), (&magnitude, &[512])],
        Value::Null,
    );
    assert_eq!(check(&dora, plain), Err("flash_lora_unsupported".into()));
}

#[test]
fn adapters_of_other_models_are_refused() {
    for config in [
        json!({"base_model_name_or_path": "ACE-Step/acestep-v15-sft"}),
        json!({"base_model_name_or_path": "m-a-p/YuE2-3B"}),
    ] {
        assert_eq!(
            check(&pair(Value::Null), config),
            Err("flash_lora_other_model".into())
        );
    }
    for metadata in [json!({"target": "dit"}), json!({"base_model": "YuE2"})] {
        assert_eq!(
            check(&pair(metadata), json!({})),
            Err("flash_lora_other_model".into())
        );
    }
    let other = |down: &str, input, output| {
        let up = down.replace("lora_A", "lora_B");
        let bytes = file(&[(down, &[2, input]), (&up, &[output, 2])], Value::Null);
        check(&bytes, json!({}))
    };
    for (down, input, output) in [
        (
            "base_model.model.layers.3.cross_attn.q_proj.lora_A.weight",
            2048,
            2048,
        ),
        (
            "base_model.model.decoder.layers.3.self_attn.k_proj.lora_A.weight",
            2048,
            512,
        ),
        ("layers.24.mlp.up_proj.lora_A.weight", 2048, 6144),
        ("layers.2.self_attn.k_proj.lora_A.weight", 2048, 512),
        ("layers.3.linear_attn.out_proj.lora_A.weight", 2048, 2048),
        ("layers.3.self_attn.k_proj.lora_A.weight", 2560, 512),
        ("layers.3.self_attn.k_proj.lora_A.weight", 2048, 1024),
    ] {
        assert_eq!(
            other(down, input, output),
            Err("flash_lora_other_model".into()),
            "{down}"
        );
    }
}

#[test]
fn incomplete_files_are_refused() {
    let complete = pair(Value::Null);
    for bytes in [
        b"not a safetensors file".to_vec(),
        complete[..complete.len() - 1].to_vec(),
        file(&[(DOWN, &[2, 2048])], Value::Null),
        file(&[(DOWN, &[2, 2048]), (UP, &[512, 4])], Value::Null),
        file(
            &[
                (DOWN, &[2, 2048]),
                (UP, &[512, 2]),
                ("3/k_proj/A", &[2, 2048]),
            ],
            Value::Null,
        ),
    ] {
        assert_eq!(check(&bytes, json!({})), Err("lora_invalid_weights".into()));
    }
    for (metadata, config) in [
        (json!({"alpha": "0"}), json!({})),
        (json!({"lora_scale": "strong"}), json!({})),
        (Value::Null, json!({"lora_alpha": -1})),
    ] {
        assert_eq!(
            check(&pair(metadata), config),
            Err("lora_invalid_weights".into())
        );
    }
}

#[test]
fn the_strength_follows_the_official_range() {
    for scale in [0.05, 1.0, 2.0] {
        assert!(ensure_scale(scale).is_ok());
    }
    for scale in [0.0, -1.0, 2.05, f64::NAN] {
        assert_eq!(
            ensure_scale(scale).unwrap_err().to_string(),
            "flash_lora_scale"
        );
    }
}
