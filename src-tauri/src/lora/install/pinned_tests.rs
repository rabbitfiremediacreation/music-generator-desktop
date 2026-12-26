use super::*;
use crate::{db::Database, lora::digest};
use serde_json::json;

fn state(root: &Path) -> AppState {
    let db = Database::open(root).unwrap();
    let mut settings = db.settings().unwrap();
    settings.models_dir = root.join("models").to_string_lossy().into_owned();
    std::fs::create_dir(&settings.models_dir).unwrap();
    db.save_settings(&settings).unwrap();
    AppState::new(db, root.into())
}

fn stage(state: &AppState) -> (Adapter, Selection, Vec<u8>) {
    let selection = Selection {
        provider: "ace-step".into(),
        synthesis: "acestep-v15-sft-Q8_0.gguf".into(),
        language: String::new(),
    };
    let source = Source {
        repository: "org/lora".into(),
        revision: "a".repeat(40),
        directory: String::new(),
        weights: None,
        local: false,
    };
    let config = b"{}".to_vec();
    let header = serde_json::to_vec(&json!({
        "decoder.layer.lora_A.weight": { "dtype": "F32", "shape": [1, 1], "data_offsets": [0, 4] },
        "decoder.layer.lora_B.weight": { "dtype": "F32", "shape": [1, 1], "data_offsets": [4, 8] },
    }))
    .unwrap();
    let mut weights = (header.len() as u64).to_le_bytes().to_vec();
    weights.extend(header);
    weights.extend([0; 8]);
    let adapter = Adapter {
        id: source.id(),
        source,
        license: None,
        base: Some("acestep-v15-sft".into()),
        base_revision: None,
        yue_stage: None,
        minimax_stage: None,
        trained: None,
        bytes: (weights.len() + config.len()) as u64,
        weights_sha256: digest(&weights),
        config_sha256: digest(&config),
    };
    let staging = state
        .db
        .root
        .join("models")
        .join(STAGING_FOLDER)
        .join(&adapter.id);
    std::fs::create_dir_all(&staging).unwrap();
    std::fs::write(staging.join(WEIGHTS), weights).unwrap();
    (adapter, selection, config)
}

#[tokio::test]
async fn publishes_verified_staged_bytes_without_overwriting_existing_pins() {
    let work = tempfile::tempdir().unwrap();
    let state = state(work.path());
    let (mut adapter, selection, config) = stage(&state);
    let cancel = CancellationToken::new();
    install_adapter(
        &state,
        &selection,
        adapter.clone(),
        &config,
        true,
        &cancel,
        |_| {},
    )
    .await
    .unwrap();

    let models = work.path().join("models");
    let target = models.join(MODEL_FOLDER).join(&adapter.id);
    let installed = read(&models, &adapter.id).unwrap();
    assert!(installed.verified(&target, &ModelVerifier::open(&state.db.root)));
    assert!(!models.join(STAGING_FOLDER).join(&adapter.id).exists());

    adapter.config_sha256 = "f".repeat(64);
    assert_eq!(
        install_adapter(&state, &selection, adapter, &config, true, &cancel, |_| {})
            .await
            .unwrap_err()
            .to_string(),
        "lora_catalog_pin_mismatch"
    );
    assert_eq!(std::fs::read(target.join(CONFIG)).unwrap(), config);
}

#[tokio::test]
async fn does_not_publish_on_cancellation_or_a_local_dimension_mismatch() {
    let work = tempfile::tempdir().unwrap();
    let state = state(work.path());
    let (adapter, selection, config) = stage(&state);
    let target = work
        .path()
        .join("models")
        .join(MODEL_FOLDER)
        .join(&adapter.id);
    let cancel = CancellationToken::new();
    let result = install_adapter(
        &state,
        &selection,
        adapter.clone(),
        &config,
        true,
        &cancel,
        |_| cancel.cancel(),
    )
    .await;
    assert!(matches!(result, Err(Error::Cancelled)));
    assert!(!target.exists());

    std::fs::write(
        work.path().join("models").join(&selection.synthesis),
        "invalid gguf",
    )
    .unwrap();
    let error = install_adapter(
        &state,
        &selection,
        adapter,
        &config,
        true,
        &CancellationToken::new(),
        |_| {},
    )
    .await
    .unwrap_err();
    assert_eq!(error.to_string(), "lora_incompatible");
    assert!(!target.exists());
}
