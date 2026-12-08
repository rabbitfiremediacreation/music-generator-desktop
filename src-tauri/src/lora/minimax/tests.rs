use super::{Stage, FAMILY, MODEL_DIRECTORY, PROVIDER};
use crate::{
    catalog,
    db::Database,
    engine::native::WavJob,
    lora,
    state::AppState,
    types::GenerateRequest,
    verification::{ModelVerifier, Verification},
};
use serde_json::json;
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

#[tokio::test]
#[ignore = "downloads two real MiniMax adapters and uses the two local pinned Q4_0 components"]
async fn queues_and_applies_real_minimax_lm_and_dit_adapters() {
    let files = PathBuf::from(std::env::var_os("MUSIC_LORA_MINIMAX_BASE").unwrap());
    assert!(files.is_absolute());
    let runtime = std::env::var_os("MUSIC_LORA_MINIMAX_NATIVE_RUNTIME").map(PathBuf::from);
    let backend =
        std::env::var("MUSIC_LORA_MINIMAX_NATIVE_BACKEND").unwrap_or_else(|_| "cuda".into());
    let data = tempfile::tempdir().unwrap();
    let models = data.path().join("models");
    let model = models.join(MODEL_DIRECTORY);
    std::fs::create_dir_all(&model).unwrap();
    let db = Database::open(data.path()).unwrap();
    let mut settings = db.settings().unwrap();
    settings.models_dir = models.to_string_lossy().into_owned();
    settings.setup_complete = true;
    db.save_settings(&settings).unwrap();
    let state = AppState::new(db, data.path().into());
    state.restore_setup().unwrap();
    let selection = catalog::Selection {
        provider: PROVIDER.into(),
        synthesis: "q4-0-q8-0-q4-0".into(),
        language: String::new(),
    };
    let profile = catalog::generation_profile(&selection).unwrap();
    let cancel = CancellationToken::new();
    if let Some(executable) = &runtime {
        assert!(matches!(
            (std::env::consts::OS, backend.as_str()),
            ("linux", "cuda") | ("macos", "metal")
        ));
        assert!(executable.is_absolute() && executable.is_file());
        let supervisor = PathBuf::from(
            std::env::var_os("MUSIC_ENGINE_QA_SUPERVISOR").expect("Set MUSIC_ENGINE_QA_SUPERVISOR"),
        );
        assert!(supervisor.is_absolute() && supervisor.is_file());
        let mut verifier = ModelVerifier::open(data.path());
        for asset in catalog::required(&selection).unwrap() {
            let relative = Path::new(&asset.file)
                .strip_prefix(MODEL_DIRECTORY)
                .unwrap();
            let original = files.join(relative);
            assert_ne!(
                verifier
                    .verify(&original, &asset.sha256, &cancel, |_, _| {})
                    .await
                    .unwrap(),
                Verification::Invalid
            );
            let target = model.join(relative);
            std::fs::create_dir_all(target.parent().unwrap()).unwrap();
            std::os::unix::fs::symlink(original, target).unwrap();
        }
    } else {
        for stage in [Stage::Lm, Stage::Dit] {
            std::os::unix::fs::symlink(files.join(stage.file()), model.join(stage.file())).unwrap();
        }
    }
    let base = GenerateRequest {
        model_selection: Some(selection.clone()),
        lyrics: "[Verse]\nMorning light across the shoreline".into(),
        prompt: "electric guitar with jazz drums".into(),
        instrumental: false,
        duration: 10.0,
        seed: 42,
        inference_options: crate::inference_options::InferenceOptions {
            minimax: Some(crate::engine::minimax_music3::MiniMaxOptions {
                num_inference_steps: Some(8),
                ..Default::default()
            }),
            ..Default::default()
        },
        ..Default::default()
    };
    let unadapted = if let Some(executable) = &runtime {
        let song = state
            .db
            .enqueue_prepared(&base, Some(&profile))
            .unwrap()
            .remove(0);
        let params = state.db.song(&song).unwrap().params;
        Some(render_native(executable, &backend, data.path(), &model, &params, &cancel).await)
    } else {
        None
    };
    for (stage, repository, directory, count, projection) in [
        (
            Stage::Lm,
            "terminusresearch/minimax-music3-lm-lora-fiona-crapple",
            "checkpoint-250",
            252,
            "model.layers.0.self_attn.q_proj.weight",
        ),
        (
            Stage::Dit,
            "cowWhySo/MiniMax-Music3-Turbo-MLX-LoRA",
            "",
            216,
            "transformer_blocks.0.attn.to_q.weight",
        ),
    ] {
        let found = lora::hub::search(data.path(), repository, &selection)
            .await
            .unwrap();
        let adapter = found
            .iter()
            .find(|adapter| {
                adapter.minimax_stage == Some(stage) && adapter.source.directory == directory
            })
            .unwrap();
        assert_eq!(adapter.base.as_deref(), Some(FAMILY));
        lora::install::install(&state, &selection, adapter.source.clone(), &cancel, |_| {})
            .await
            .unwrap();
        let song = state
            .db
            .enqueue_prepared(
                &GenerateRequest {
                    lora: Some(
                        serde_json::from_value(json!({"id": adapter.id, "scale": 0.8})).unwrap(),
                    ),
                    ..base.clone()
                },
                Some(&profile),
            )
            .unwrap()
            .remove(0);
        let params = state.db.song(&song).unwrap().params;
        assert_eq!(
            params["lora_adapter"]["minimax_stage"],
            serde_json::to_value(stage).unwrap()
        );
        let adapter_folder = models.join(lora::MODEL_FOLDER).join(&adapter.id);
        let config =
            serde_json::from_slice(&std::fs::read(adapter_folder.join(lora::CONFIG)).unwrap())
                .unwrap();
        let weights = super::weights(&adapter_folder.join(lora::WEIGHTS), &config, stage).unwrap();
        let input = model.join(stage.file());
        let matrices = weights.bind(&File::open(&input).unwrap()).unwrap();
        assert_eq!(matrices.len(), count);
        let projection = &matrices[projection];
        let before = sample(&input, projection.offset);
        let scratch = super::model(data.path(), &models, &selection, &params, &cancel)
            .await
            .unwrap()
            .unwrap();
        let changed = sample(&scratch.path().join(stage.file()), projection.offset);
        assert_ne!(before, changed);
        let other = if stage == Stage::Lm {
            Stage::Dit
        } else {
            Stage::Lm
        };
        assert_eq!(
            scratch.path().join(other.file()).canonicalize().unwrap(),
            model.join(other.file()).canonicalize().unwrap()
        );
        if let (Some(executable), Some(unadapted)) = (&runtime, &unadapted) {
            let rendered = render_native(
                executable,
                &backend,
                data.path(),
                scratch.path(),
                &params,
                &cancel,
            )
            .await;
            assert_ne!(&rendered, unadapted, "{stage:?} left the WAV unchanged");
        }
        drop(scratch);
        assert_eq!(before, sample(&input, projection.offset));
        println!(
            "{stage:?}: {count} matched projections, base={} adapted={}",
            lora::digest(&before),
            lora::digest(&changed)
        );
    }
    if let (Some(executable), Some(unadapted)) = (&runtime, &unadapted) {
        let song = state
            .db
            .enqueue_prepared(&base, Some(&profile))
            .unwrap()
            .remove(0);
        let params = state.db.song(&song).unwrap().params;
        let fresh =
            render_native(executable, &backend, data.path(), &model, &params, &cancel).await;
        assert_eq!(
            &fresh, unadapted,
            "a previous job altered the fresh base WAV"
        );
    }
}

async fn render_native(
    executable: &Path,
    backend: &str,
    data: &Path,
    model: &Path,
    params: &serde_json::Value,
    cancel: &CancellationToken,
) -> String {
    let job = WavJob {
        executable,
        model_folder: model,
        data_root: data,
        log_name: "minimax-lora-qa.log",
        backend,
        timeout: Duration::from_secs(30 * 60),
    };
    let (wav, extension, metadata) =
        crate::engine::minimax_music3::generate(&job, params, cancel, |_| {})
            .await
            .unwrap_or_else(|error| {
                panic!(
                    "{error}\n{}",
                    std::fs::read_to_string(data.join("logs/minimax-lora-qa.log"))
                        .unwrap_or_default()
                );
            });
    assert_eq!(extension, "wav");
    assert_eq!(metadata["audio_format"]["channels"], 2);
    assert!(wav.len() > 44);
    let digest = lora::digest(&wav);
    println!("MiniMax {backend} WAV SHA-256 {digest}");
    digest
}

fn sample(path: &std::path::Path, offset: u64) -> [u8; 8192] {
    let mut bytes = [0; 8192];
    let mut file = File::open(path).unwrap();
    file.seek(SeekFrom::Start(offset)).unwrap();
    file.read_exact(&mut bytes).unwrap();
    bytes
}
