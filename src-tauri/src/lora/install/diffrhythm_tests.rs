use super::super::Adapter;
use super::*;
use crate::{db::Database, types::GenerateRequest, verification::ModelVerifier};
use serde_json::json;

fn diffrhythm_request() -> (GenerateRequest, Source) {
    let selection = Selection {
        provider: "diffrhythm2".into(),
        synthesis: "diffrhythm2/model.safetensors".into(),
        language: String::new(),
    };
    let source = Source {
        repository: "m-a-a-p/DiffRhythm2-MixGRPO-LoRA".into(),
        revision: "8e3f4d0c4b492e12029b88554ec926bd32750b3f".into(),
        directory: String::new(),
        weights: None,
        local: false,
    };
    let request = GenerateRequest {
        model_selection: Some(selection),
        style: "quiet guitar".into(),
        lyrics: "[verse]\nMidnight lights over the skyline".into(),
        instrumental: false,
        duration: 10.0,
        seed: 42,
        lora: Some(serde_json::from_value(json!({"id": source.id(), "scale": 0.8})).unwrap()),
        ..Default::default()
    };
    (request, source)
}

fn diffrhythm_state(root: &Path) -> AppState {
    let db = Database::open(root).unwrap();
    let mut settings = db.settings().unwrap();
    settings.models_dir = root.join("models").to_string_lossy().into_owned();
    settings.setup_complete = true;
    // The studio can select another provider while this DiffRhythm job is queued.
    assert_eq!(settings.model_provider, "ace-step");
    db.save_settings(&settings).unwrap();
    let state = AppState::new(db, root.into());
    state.restore_setup().unwrap();
    state
}

#[test]
fn accepts_only_unspecified_or_catalog_base_revisions_for_diffrhythm_adapters() {
    let (request, source) = diffrhythm_request();
    let selection = request.model_selection.as_ref().unwrap();
    let mut adapter = Adapter {
        id: source.id(),
        source,
        license: None,
        base: Some("diffrhythm2".into()),
        base_revision: None,
        yue_stage: None,
        minimax_stage: None,
        trained: None,
        bytes: 0,
        weights_sha256: String::new(),
        config_sha256: String::new(),
    };
    assert!(adapter.supports(selection));
    let checkpoint = crate::catalog::required(selection)
        .unwrap()
        .into_iter()
        .find(|asset| asset.file == selection.synthesis)
        .unwrap();
    adapter.base_revision = Some(checkpoint.source.unwrap().revision);
    assert!(adapter.supports(selection));
    adapter.base_revision = Some("0000000000000000000000000000000000000000".into());
    assert!(!adapter.supports(selection));
}

#[tokio::test]
#[ignore = "downloads a pinned public DiffRhythm 2 adapter and requires the local base checkpoint"]
async fn queues_the_diffrhythm_adapter_for_the_pinned_dit() {
    let work = tempfile::tempdir().unwrap();
    let models = work.path().join("models");
    std::fs::create_dir_all(models.join("diffrhythm2")).unwrap();
    let (request, source) = diffrhythm_request();
    let selection = request.model_selection.as_ref().unwrap();
    let checkpoint = std::env::var_os("MUSIC_LORA_QA_DIFF_BASE").unwrap();
    std::os::unix::fs::symlink(checkpoint, models.join(&selection.synthesis)).unwrap();
    let state = diffrhythm_state(work.path());
    let id = source.id();
    let matches = hub::search(&state.db.root, "MixGRPO", selection)
        .await
        .unwrap();
    assert!(matches
        .iter()
        .any(|adapter| adapter.id == id && adapter.supports(selection)));
    install(&state, selection, source, &CancellationToken::new(), |_| {})
        .await
        .unwrap();
    let song = state.db.enqueue_prepared(&request, None).unwrap().remove(0);
    let params = state.db.song(&song).unwrap().params;
    let (adapter, requested) = crate::lora::saved(&state.db.root, &models, selection, &params)
        .unwrap()
        .unwrap();
    assert_eq!(
        params["lora_adapter"]["source"]["revision"],
        "8e3f4d0c4b492e12029b88554ec926bd32750b3f"
    );
    let args = crate::lora::python_arguments(&models, &adapter, &requested);
    assert_eq!(args[0], "--lora-dir");
    assert_eq!(args[1], models.join("loras").join(id).to_string_lossy());
    assert_eq!(args[2], "--lora-strength=0.8");
    let error = crate::engine::diffrhythm2::generate(
        &work.path().join("old-runtime/diffrhythm2-synth"),
        &state.db.root,
        &state.db.settings().unwrap(),
        selection,
        &params,
        &CancellationToken::new(),
        |_| {},
    )
    .await
    .unwrap_err();
    assert_eq!(error.to_string(), "lora_rebuild_runtime");
}

#[tokio::test]
#[ignore = "requires the experimental Linux CUDA runner, NVIDIA GPU, pinned models and Hugging Face access"]
async fn diffrhythm_lora_changes_wav_without_affecting_the_next_job() {
    let work = tempfile::tempdir().unwrap();
    let models = work.path().join("models");
    std::fs::create_dir(&models).unwrap();
    let checkpoint =
        std::path::PathBuf::from(std::env::var_os("MUSIC_LORA_QA_DIFF_MODELS").unwrap());
    let executable =
        std::path::PathBuf::from(std::env::var_os("MUSIC_LORA_QA_DIFF_RUNTIME").unwrap());
    let supervisor = std::path::PathBuf::from(
        std::env::var_os("MUSIC_ENGINE_QA_SUPERVISOR").expect("Set MUSIC_ENGINE_QA_SUPERVISOR"),
    );
    assert!(checkpoint.is_absolute() && executable.is_absolute());
    assert!(supervisor.is_absolute() && supervisor.is_file());
    std::os::unix::fs::symlink(checkpoint, models.join("diffrhythm2")).unwrap();
    let state = diffrhythm_state(work.path());
    let (request, source) = diffrhythm_request();
    let selection = request.model_selection.as_ref().unwrap();
    let cancel = CancellationToken::new();
    let mut verifier = ModelVerifier::open(&state.db.root);
    assert!(
        crate::catalog::verify(selection, &models, &mut verifier, &cancel)
            .await
            .unwrap(),
        "Expected the complete catalog-pinned DiffRhythm 2 profile"
    );
    install(&state, selection, source, &cancel, |_| {})
        .await
        .unwrap();
    let settings = state.db.settings().unwrap();
    let profile = crate::catalog::generation_profile(selection).unwrap();
    let mut base = request.clone();
    base.lora = None;
    let mut outputs = Vec::new();
    for request in [&base, &request, &base] {
        let song = state
            .db
            .enqueue_prepared(request, Some(&profile))
            .unwrap()
            .remove(0);
        let params = state.db.song(&song).unwrap().params;
        let (audio, format, meta) = crate::engine::diffrhythm2::generate(
            &executable,
            &state.db.root,
            &settings,
            selection,
            &params,
            &cancel,
            |_| {},
        )
        .await
        .unwrap_or_else(|error| {
            panic!(
                "{error}\n{}",
                std::fs::read_to_string(state.db.root.join("logs/diffrhythm2.log"))
                    .unwrap_or_default()
            );
        });
        assert_eq!(format, "wav");
        assert_eq!(meta["audio_format"]["channels"], 1);
        assert!(audio.len() > 44);
        outputs.push(super::super::digest(&audio));
        println!("DiffRhythm 2 WAV SHA-256 {}", outputs.last().unwrap());
    }
    assert_eq!(outputs[0], outputs[2]);
    assert_ne!(outputs[0], outputs[1]);
}
