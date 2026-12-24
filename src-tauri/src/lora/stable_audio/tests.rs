use super::{weights, PROVIDER};
use crate::lora::gguf_weights::{checkpoint, merge};
use crate::{catalog, db::Database, lora, state::AppState, types::GenerateRequest};
use serde_json::json;
use std::{
    path::{Path, PathBuf},
    process::Command,
};
use tokio_util::sync::CancellationToken;

#[tokio::test]
#[ignore = "requires both public adapters, the four local Stable Audio GGUFs, and the macOS audio.cpp plugin"]
async fn stable_audio_adapters_change_native_audio_without_touching_the_base() {
    let weights = PathBuf::from(std::env::var_os("MUSIC_LORA_STABLE_WEIGHTS").unwrap());
    let executable = PathBuf::from(std::env::var_os("MUSIC_LORA_STABLE_PROBE").unwrap());
    let plugin = PathBuf::from(std::env::var_os("MUSIC_LORA_STABLE_PLUGIN").unwrap());
    let work = tempfile::tempdir().unwrap();
    let models = work.path().join("models");
    let db = Database::open(work.path()).unwrap();
    let mut settings = db.settings().unwrap();
    settings.models_dir = models.to_string_lossy().into_owned();
    settings.setup_complete = true;
    db.save_settings(&settings).unwrap();
    let state = AppState::new(db, work.path().into());
    state.restore_setup().unwrap();
    let cancel = CancellationToken::new();
    for (family, repository, revision) in [
        (
            "small-music",
            "itslenoid/stable-audio-3-small-music-lofi-jazz-lora",
            "9915faaf1101cde9c09dc1d7c45f63e71c2a4cab",
        ),
        (
            "medium",
            "motiftechnologies/stable-audio-3-maqam-lora",
            "3e1d9aa6fcb72a619b4ced00a240c5039f76daf0",
        ),
    ] {
        let selection = catalog::Selection {
            provider: PROVIDER.into(),
            synthesis: format!("stable-audio-3-{family}-f16"),
            language: String::new(),
        };
        let found = lora::hub::search(&state.db.root, repository, &selection)
            .await
            .unwrap();
        let adapter = found
            .iter()
            .find(|adapter| adapter.base.as_deref() == Some(&format!("stable-audio-3-{family}")))
            .unwrap();
        assert_eq!(adapter.source.revision, revision);
        for precision in ["f16", "q8_0"] {
            let selection = catalog::Selection {
                synthesis: format!("stable-audio-3-{family}-{precision}"),
                ..selection.clone()
            };
            let (_, base) = checkpoint(&selection).unwrap();
            let base = models.join(base);
            std::fs::create_dir_all(base.parent().unwrap()).unwrap();
            std::os::unix::fs::symlink(weights.join(base.file_name().unwrap()), &base).unwrap();
            lora::install::install(&state, &selection, adapter.source.clone(), &cancel, |_| {})
                .await
                .unwrap();
            let request = GenerateRequest {
                model_selection: Some(selection.clone()),
                prompt: "a hand-played modal jazz instrumental with warm tape and piano".into(),
                instrumental: true,
                duration: 5.0,
                seed: 42,
                lora: Some(
                    serde_json::from_value(json!({"id": adapter.id, "scale": 0.8})).unwrap(),
                ),
                ..Default::default()
            };
            let profile = catalog::generation_profile(&selection).unwrap();
            let song = state
                .db
                .enqueue_prepared(&request, Some(&profile))
                .unwrap()
                .remove(0);
            let params = state.db.song(&song).unwrap().params;
            assert_eq!(params["lora_adapter"]["source"]["revision"], revision);
            let other_family = if family == "medium" {
                "small-music"
            } else {
                "medium"
            };
            let other = catalog::Selection {
                synthesis: format!("stable-audio-3-{other_family}-{precision}"),
                ..selection.clone()
            };
            assert!(matches!(
                lora::saved(work.path(), &models, &other, &params),
                Err(crate::error::Error::Message(error)) if error == "lora_incompatible"
            ));
            let mut bypass = params.clone();
            bypass["lora"]["scale"] = json!(0);
            assert!(
                lora::gguf_model(work.path(), &models, &selection, &bypass, &cancel)
                    .await
                    .unwrap()
                    .is_none()
            );
            let (scratch, adapted) =
                lora::gguf_model(work.path(), &models, &selection, &params, &cancel)
                    .await
                    .unwrap()
                    .unwrap();
            let before = render(&executable, &plugin, &base, &work.path().join("before.wav"));
            let with_adapter = render(
                &executable,
                &plugin,
                &adapted,
                &work.path().join("adapted.wav"),
            );
            drop(scratch);
            let after = render(&executable, &plugin, &base, &work.path().join("after.wav"));
            assert_eq!(before, after);
            assert_ne!(before, with_adapter);
            println!(
                "{family} {precision}: base={} adapted={}",
                lora::digest(&before),
                lora::digest(&with_adapter)
            );
        }
    }
}

/// Write a rank 1 adapter as `save_lora_checkpoint` of the official MLX trainer lays it out.
fn trained_adapter(path: &Path) {
    let config = json!({
        "rank": 1, "alpha": 1, "adapter_type": "dora-rows", "include": null,
        "exclude": ["to_timestep_embed"], "step": 500, "epoch": 24, "base_model": "sa3-sm-music",
    });
    let mut header = json!({"__metadata__": {"lora_config": config.to_string()}});
    let mut end = 0;
    for layer in [
        "model.transformer.layers.0.self_attn.to_qkv",
        "conditioners.seconds_total.embedder.embedding.1",
    ] {
        for (part, shape) in [
            ("lora_A", vec![1, 4]),
            ("lora_B", vec![3, 1]),
            ("magnitude", vec![3]),
        ] {
            let start = end;
            end += shape.iter().product::<u64>() * 2;
            header[format!("{layer}.parametrizations.weight.0.{part}")] =
                json!({"dtype": "F16", "shape": shape, "data_offsets": [start, end]});
        }
    }
    let header = header.to_string();
    let mut file = (header.len() as u64).to_le_bytes().to_vec();
    file.extend(header.as_bytes());
    file.resize(file.len() + end as usize, 0);
    std::fs::write(path, file).unwrap();
}

#[test]
fn reads_adapters_of_the_training_runner() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("adapter_model.safetensors");
    trained_adapter(&path);
    let adapter = weights(&path, &json!({}), "stable-audio-3-small-music").unwrap();
    assert_eq!(adapter.scaling, 1.0);
    assert!(adapter
        .layers
        .values()
        .all(|layer| layer.magnitude.is_some()));
    assert_eq!(
        adapter.layers.keys().collect::<Vec<_>>(),
        [
            "model_weights/conditioner.conditioners.seconds_total.embedder.embedding.1.weight",
            "model_weights/model.model.transformer.layers.0.self_attn.to_qkv.weight",
        ]
    );
    assert!(weights(&path, &json!({}), "stable-audio-3-medium").is_err());
}

#[test]
#[ignore = "requires an adapter of the training runner, the Small Music F16 GGUF, and the macOS audio.cpp plugin"]
fn a_trained_adapter_changes_native_audio_without_touching_the_base() {
    let input = |name| PathBuf::from(std::env::var_os(name).unwrap());
    let adapter = input("MUSIC_LORA_STABLE_ADAPTER").join("adapter_model.safetensors");
    let base = input("MUSIC_LORA_STABLE_WEIGHTS").join("stable-audio-3-small-music-f16.gguf");
    let (executable, plugin) = (
        input("MUSIC_LORA_STABLE_PROBE"),
        input("MUSIC_LORA_STABLE_PLUGIN"),
    );
    let work = tempfile::tempdir().unwrap();
    let audio = |model: &Path, name| render(&executable, &plugin, model, &work.path().join(name));
    let adapter = weights(&adapter, &json!({}), "stable-audio-3-small-music").unwrap();
    let (_scratch, adapted) =
        merge::apply(&base, work.path(), adapter, 1.0, &CancellationToken::new()).unwrap();
    let before = audio(&base, "before.wav");
    assert_ne!(before, audio(&adapted, "adapted.wav"));
    assert_eq!(before, audio(&base, "after.wav"));
}

fn render(probe: &Path, plugin: &Path, checkpoint: &Path, destination: &Path) -> Vec<u8> {
    let spec = plugin
        .parent()
        .unwrap()
        .join("model_specs/stable_audio.json");
    let run = Command::new(probe)
        .arg(plugin)
        .args([
            "--task",
            "gen",
            "--family",
            "stable_audio",
            "--backend",
            "metal",
            "--model",
        ])
        .arg(checkpoint)
        .arg("--model-spec-override")
        .arg(spec)
        .args([
            "--text",
            "a hand-played modal jazz instrumental with warm tape and piano",
            "--request-option",
            "duration_sec=2",
            "--request-option",
            "num_inference_steps=8",
            "--request-option",
            "guidance_scale=3",
            "--request-option",
            "duration_padding_sec=0",
            "--seed",
            "42",
            "--out",
        ])
        .arg(destination)
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    std::fs::read(destination).unwrap()
}
