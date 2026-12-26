use super::*;
use crate::lora::{fixtures, flash::tests::pair};
use serde_json::json;

fn base(weights: &[u8], config: Value) -> std::result::Result<Base, String> {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("lora.safetensors");
    std::fs::write(&file, weights).unwrap();
    let base = Base::of(&file, &config).map_err(|error| error.to_string())?;
    base.verify(&file, &config)
        .map_err(|error| error.to_string())?;
    Ok(base)
}

#[test]
fn an_adapter_belongs_to_the_model_it_names() {
    let (stable, ace) = (fixtures::stable_audio(500), fixtures::ace_step(500));
    let found = base(&stable.weights, json!({})).unwrap();
    assert_eq!(found.family, "stable-audio-3-small-music");
    assert!(found.revision.unwrap().starts_with("8bdfb53c"));
    let config = serde_json::from_slice(&ace.config).unwrap();
    let found = base(&ace.weights, config).unwrap();
    assert_eq!(found.family, "acestep-v15-sft");
    assert_eq!(found.revision.as_deref(), Some("c410d249"));
    let found = base(&pair(Value::Null), json!({"lora_alpha": 8})).unwrap();
    assert_eq!(found.family, crate::flash::PROVIDER);
}

#[test]
fn unknown_and_contradicting_adapters_are_refused() {
    let (stable, ace) = (fixtures::stable_audio(500), fixtures::ace_step(500));
    let sft = json!({"base_model_name_or_path": "ACE-Music/acestep-v15-sft"});
    for (weights, config, error) in [
        (&stable.weights, sft.clone(), "lora_ambiguous_base"),
        (
            &ace.weights,
            json!({"peft_type": "LORA"}),
            "flash_lora_other_model",
        ),
        (&ace.weights, sft, "lora_invalid_weights"),
    ] {
        assert_eq!(base(weights, config).err().as_deref(), Some(error));
    }
}
