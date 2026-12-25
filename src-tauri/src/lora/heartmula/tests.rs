use crate::{
    catalog::{self, Selection},
    db::Database,
    lora,
    types::GenerateRequest,
    verification::{ModelVerifier, Verification},
};
use serde_json::json;
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

#[tokio::test]
#[ignore = "requires both pinned HeartMuLa Q8 GGUF files and the local Safetensors QA fixtures"]
async fn queues_heartmula_adapters_for_their_exact_revision() {
    let fixtures = PathBuf::from(std::env::var_os("MUSIC_LORA_HEARTMULA_FIXTURES").unwrap());
    let work = tempfile::tempdir().unwrap();
    let models = work.path().join("models");
    let db = Database::open(work.path()).unwrap();
    let mut settings = db.settings().unwrap();
    settings.models_dir = models.to_string_lossy().into_owned();
    settings.setup_complete = true;
    db.save_settings(&settings).unwrap();
    let cancel = CancellationToken::new();
    let selections =
        ["heartmula-oss-3b-q8_0", "heartmula-oss-3b-hny-q8_0"].map(|synthesis| Selection {
            provider: super::PROVIDER.into(),
            synthesis: synthesis.into(),
            language: String::new(),
        });
    for (index, label) in ["original", "hny"].into_iter().enumerate() {
        let selection = &selections[index];
        let (family, relative) = lora::gguf_weights::checkpoint(selection).unwrap();
        let base = models.join(relative);
        std::fs::create_dir_all(base.parent().unwrap()).unwrap();
        let checkpoint = fixtures.join(format!("{label}-q8.gguf"));
        std::os::unix::fs::symlink(&checkpoint, &base).unwrap();
        let adapter = register_fixture(
            work.path(),
            &models,
            &fixtures.join(format!("{label}-fixture")),
            &family,
            &cancel,
        )
        .await;
        let request = GenerateRequest {
            model_selection: Some(selection.clone()),
            lyrics: "[Verse]\nMorning light across the shoreline".into(),
            prompt: "jazz".into(),
            instrumental: false,
            duration: 5.0,
            seed: 42,
            lora: Some(serde_json::from_value(json!({"id": adapter.id, "scale": 0.8})).unwrap()),
            ..Default::default()
        };
        let profile = catalog::generation_profile(selection).unwrap();
        let song = db
            .enqueue_prepared(&request, Some(&profile))
            .unwrap()
            .remove(0);
        let params = db.song(&song).unwrap().params;
        assert_eq!(
            params["lora_adapter"]["base_revision"],
            adapter.base_revision.unwrap()
        );
        assert!(lora::saved(work.path(), &models, &selections[1 - index], &params).is_err());
        let (scratch, adapted) =
            lora::gguf_model(work.path(), &models, selection, &params, &cancel)
                .await
                .unwrap()
                .unwrap();
        let executable = PathBuf::from(std::env::var_os("MUSIC_LORA_HEARTMULA_PROBE").unwrap());
        let plugin = PathBuf::from(std::env::var_os("MUSIC_LORA_HEARTMULA_PLUGIN").unwrap());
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
            "{label}: base={} adapted={}",
            lora::digest(&before),
            lora::digest(&with_adapter)
        );
    }
}

async fn register_fixture(
    data: &Path,
    models: &Path,
    fixture: &Path,
    family: &str,
    cancel: &CancellationToken,
) -> lora::Adapter {
    let source = lora::Source {
        repository: format!("fixture/{family}"),
        revision: "0101010101010101010101010101010101010101".into(),
        directory: String::new(),
        weights: None,
        local: false,
    };
    let folder = models.join(lora::MODEL_FOLDER).join(source.id());
    std::fs::create_dir_all(&folder).unwrap();
    let config_bytes = std::fs::read(fixture.join(lora::CONFIG)).unwrap();
    let config: serde_json::Value = serde_json::from_slice(&config_bytes).unwrap();
    let weights = std::fs::read(fixture.join(lora::WEIGHTS)).unwrap();
    let hashes = [lora::digest(&config_bytes), lora::digest(&weights)];
    let mut verifier = ModelVerifier::open(data);
    for (file, bytes, digest) in [
        (lora::CONFIG, &config_bytes, &hashes[0]),
        (lora::WEIGHTS, &weights, &hashes[1]),
    ] {
        let path = folder.join(file);
        std::fs::write(&path, bytes).unwrap();
        assert_ne!(
            verifier
                .verify(&path, digest, cancel, |_, _| {})
                .await
                .unwrap(),
            Verification::Invalid
        );
    }
    let adapter = lora::Adapter {
        id: source.id(),
        source,
        license: None,
        base: Some(family.into()),
        base_revision: config["revision"].as_str().map(str::to_owned),
        bytes: (config_bytes.len() + weights.len()) as u64,
        weights_sha256: hashes[1].clone(),
        config_sha256: hashes[0].clone(),
        yue_stage: None,
        minimax_stage: None,
        trained: None,
    };
    std::fs::write(
        folder.join(lora::MANIFEST),
        serde_json::to_vec(&adapter).unwrap(),
    )
    .unwrap();
    adapter
}

fn render(probe: &Path, plugin: &Path, checkpoint: &Path, destination: &Path) -> Vec<u8> {
    let run = std::process::Command::new(probe)
        .arg(plugin)
        .args([
            "--task",
            "gen",
            "--family",
            "heartmula",
            "--backend",
            "metal",
            "--model",
        ])
        .arg(checkpoint)
        .args([
            "--lyrics",
            "Morning light across the shoreline",
            "--request-option",
            "duration_sec=5",
            "--request-option",
            "tags=jazz",
            "--request-option",
            "num_inference_steps=8",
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
