use super::PROVIDER;
use crate::lora::gguf_weights::checkpoint;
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
