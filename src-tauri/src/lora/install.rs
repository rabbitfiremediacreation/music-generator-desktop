use super::{
    catalog::Entry, checked, directory, hub, read, tensors, Adapter, Source, CONFIG, MANIFEST,
    MODEL_FOLDER, STAGING_FOLDER, WEIGHTS,
};
use crate::{
    catalog::Selection,
    download::{self, DownloadProgress},
    error::{message, Error, Result},
    manifest::Model,
    runtime::OperationKind,
    state::AppState,
    verification::{ModelVerifier, Verification},
};
use std::path::Path;
use tokio_util::sync::CancellationToken;

pub(super) async fn install(
    state: &AppState,
    selection: &Selection,
    source: Source,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress),
) -> Result<()> {
    install_from(state, selection, source, None, cancel, progress).await
}

pub(super) async fn install_pinned(
    state: &AppState,
    selection: &Selection,
    entry: &Entry,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress),
) -> Result<()> {
    install_from(
        state,
        selection,
        entry.source.clone(),
        Some(entry),
        cancel,
        progress,
    )
    .await
}

async fn install_from(
    state: &AppState,
    selection: &Selection,
    source: Source,
    expected: Option<&Entry>,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress),
) -> Result<()> {
    let (adapter, config) = tokio::select! {
        biased;
        _ = cancel.cancelled() => return Err(Error::Cancelled),
        result = hub::pinned(&state.db.root, source, &selection.provider, expected) => result?,
    };
    if !adapter.supports(selection) {
        return Err(message("lora_incompatible"));
    }
    install_adapter(
        state,
        selection,
        adapter,
        &config,
        expected.is_some(),
        cancel,
        progress,
    )
    .await
}

async fn install_adapter(
    state: &AppState,
    selection: &Selection,
    adapter: Adapter,
    config: &[u8],
    curated: bool,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress),
) -> Result<()> {
    let settings = state.db.settings()?;
    let models = Path::new(&settings.models_dir);
    let target = directory(models, MODEL_FOLDER, &adapter.id)?;
    let mut verifier = ModelVerifier::open(&state.db.root);
    if target.exists() {
        let installed = read(models, &adapter.id)?;
        if curated
            && (installed.weights_sha256 != adapter.weights_sha256
                || installed.config_sha256 != adapter.config_sha256
                || installed.bytes != adapter.bytes
                || installed.base != adapter.base
                || installed.base_revision != adapter.base_revision
                || installed.yue_stage != adapter.yue_stage
                || installed.minimax_stage != adapter.minimax_stage)
        {
            return Err(message("lora_catalog_pin_mismatch"));
        }
        return if installed.verified(&target, &verifier) {
            Ok(())
        } else {
            Err(message("lora_missing"))
        };
    }
    let staging = directory(models, STAGING_FOLDER, &adapter.id)?;
    std::fs::create_dir_all(&staging)?;
    for file in [CONFIG, MANIFEST, WEIGHTS, "adapter_model.safetensors.part"] {
        checked(&staging.join(file), false)?;
    }
    let weights = Model {
        file: WEIGHTS.into(),
        estimated_bytes: adapter.bytes - config.len() as u64,
        sha256: adapter.weights_sha256.clone(),
        kind: "LoRA".into(),
    };
    let client = download::client()?;
    let url = adapter.source.file_url(adapter.source.weights_name());
    let path = download::fetch(
        || crate::hugging_face_token::get(&client, &url, &state.db.root),
        Some(weights.estimated_bytes),
        &staging,
        &weights,
        &mut verifier,
        cancel,
        progress,
    )
    .await?;
    if let Some(expected) = adapter.yue_stage {
        if super::yue2::stage(&tensors::load_pairs(&path, tensors::Format::Yue)?)? != expected {
            return Err(message("lora_invalid_weights"));
        }
    } else if selection.provider == "audiocraft" {
        super::musicgen::verify_dimensions(&path)?;
    } else if selection.provider == super::minimax::PROVIDER {
        let stage = adapter
            .minimax_stage
            .ok_or_else(|| message("lora_incompatible"))?;
        super::minimax::weights(&path, &serde_json::from_slice(config)?, stage)?;
    } else if super::uses_gguf_weights(&selection.provider) {
        let family = adapter
            .base
            .as_deref()
            .ok_or_else(|| message("lora_incompatible"))?;
        let weights = super::gguf_adapter_weights(
            &selection.provider,
            &path,
            &serde_json::from_slice(config)?,
            family,
        )?;
        if curated {
            let (_, base) = super::gguf_weights::checkpoint(selection)
                .ok_or_else(|| message("lora_incompatible"))?;
            let base = models.join(base);
            if base.is_file() {
                weights.bind(&std::fs::File::open(base)?)?;
            }
        }
    } else if curated
        && selection.provider == "ace-step"
        && models.join(&selection.synthesis).is_file()
    {
        tensors::verify_ace_dimensions(&path, &models.join(&selection.synthesis))?;
    } else {
        tensors::read_pairs(&path)?;
    }
    let configuration = staging.join(CONFIG);
    crate::paths::write_private(&configuration, config)?;
    if verifier
        .verify(&configuration, &adapter.config_sha256, cancel, |_, _| {})
        .await?
        == Verification::Invalid
    {
        return Err(message("lora_invalid_source"));
    }
    crate::paths::write_private(&staging.join(MANIFEST), &serde_json::to_vec(&adapter)?)?;

    // The engine scans adapter names on startup. Publish the directory and refresh together.
    let _operation = tokio::select! {
        biased;
        _ = cancel.cancelled() => return Err(Error::Cancelled),
        operation = state.runtime.begin(OperationKind::ModelActivation) => operation?,
    };
    std::fs::create_dir_all(models.join(MODEL_FOLDER))?;
    let moves = [CONFIG, WEIGHTS].map(|name| -> Result<_> {
        Ok((
            staging
                .join(name)
                .canonicalize()?
                .to_string_lossy()
                .into_owned(),
            target.join(name),
        ))
    });
    let [config_move, weights_move] = moves;
    let moves = [config_move?, weights_move?];
    std::fs::rename(&staging, &target)?;
    if let Err(error) = verifier.relocate(&moves) {
        let _ = std::fs::rename(&target, &staging);
        return Err(error);
    }
    state.refresh_engine_models();
    Ok(())
}

#[cfg(all(test, unix))]
mod diffrhythm_tests;

#[cfg(test)]
mod pinned_tests;

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::{db::Database, types::GenerateRequest};
    use serde_json::json;

    #[tokio::test]
    #[ignore = "downloads the public MusicGen Small Afrobeats adapter"]
    async fn installs_and_queues_the_musicgen_decoder() {
        let work = tempfile::tempdir().unwrap();
        let models = work.path().join("models");
        std::fs::create_dir(&models).unwrap();
        let selection = Selection {
            provider: "audiocraft".into(),
            synthesis: "musicgen-small".into(),
            language: String::new(),
        };
        let db = Database::open(work.path()).unwrap();
        let mut settings = db.settings().unwrap();
        settings.models_dir = models.to_string_lossy().into_owned();
        settings.setup_complete = true;
        db.save_settings(&settings).unwrap();
        let state = AppState::new(db, work.path().into());
        state.restore_setup().unwrap();
        let found = hub::search(
            &state.db.root,
            "ogbanugot/musicgen-small-lora-afrobeats",
            &selection,
        )
        .await
        .unwrap();
        let adapter = found.first().unwrap();
        assert_eq!(
            adapter.source.revision,
            "a1d4f520944c398aaaef6c1b36b43fe474b06fda"
        );
        install(
            &state,
            &selection,
            adapter.source.clone(),
            &CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap();
        let request = GenerateRequest {
            model_selection: Some(selection.clone()),
            prompt: "percussive bass and hand drums".into(),
            instrumental: false,
            duration: 1.0,
            seed: 42,
            lora: Some(serde_json::from_value(json!({"id": adapter.id, "scale": 0.8})).unwrap()),
            ..Default::default()
        };
        let profile = crate::catalog::generation_profile(&selection).unwrap();
        let song = state
            .db
            .enqueue_prepared(&request, Some(&profile))
            .unwrap()
            .remove(0);
        let params = state.db.song(&song).unwrap().params;
        assert_eq!(
            params["lora_adapter"]["source"]["revision"],
            adapter.source.revision
        );
        assert_eq!(params["lora"]["scale"], 0.8);
        assert!(
            super::super::saved(&state.db.root, &models, &selection, &params)
                .unwrap()
                .is_some()
        );
        let magnet = Selection {
            synthesis: "magnet-small-30secs".into(),
            ..selection
        };
        assert!(super::super::saved(&state.db.root, &models, &magnet, &params).is_err());
    }

    #[tokio::test]
    #[ignore = "downloads two public YuE2 adapters and requires the local YuE2 BF16 GGUF"]
    async fn queues_yue_ar_and_nar_with_independent_strengths() {
        let work = tempfile::tempdir().unwrap();
        let models = work.path().join("models");
        std::fs::create_dir_all(models.join("yue2")).unwrap();
        let checkpoint = std::env::var_os("MUSIC_LORA_QA_YUE_BASE").unwrap();
        std::os::unix::fs::symlink(checkpoint, models.join("yue2/YuE2-3B-BF16.gguf")).unwrap();
        let selection = Selection {
            provider: "yue2".into(),
            synthesis: "yue2/YuE2-3B-BF16.gguf".into(),
            language: String::new(),
        };
        let db = Database::open(work.path()).unwrap();
        let mut settings = db.settings().unwrap();
        settings.models_dir = models.to_string_lossy().into_owned();
        settings.setup_complete = true;
        db.save_settings(&settings).unwrap();
        let state = AppState::new(db, work.path().into());
        state.restore_setup().unwrap();
        let candidates = hub::search(
            &state.db.root,
            "monsterovich/yue2-keygen-music-lora",
            &selection,
        )
        .await
        .unwrap();
        let ar = candidates
            .iter()
            .find(|candidate| candidate.yue_stage == Some(crate::lora::yue2::Stage::Ar))
            .unwrap();
        let nar = candidates
            .iter()
            .find(|candidate| candidate.yue_stage == Some(crate::lora::yue2::Stage::Nar))
            .unwrap();
        let cancel = CancellationToken::new();
        for candidate in [ar, nar] {
            assert_eq!(
                candidate.source.revision,
                "c1ff6ec5b3907673ece0d245725addce340082ed"
            );
            install(
                &state,
                &selection,
                candidate.source.clone(),
                &cancel,
                |_| {},
            )
            .await
            .unwrap();
        }
        let request = GenerateRequest {
            model_selection: Some(selection.clone()),
            prompt: "chiptune".into(),
            lyrics: "[verse]\nMidnight lights over the skyline".into(),
            instrumental: false,
            duration: 10.0,
            seed: 42,
            lora: Some(serde_json::from_value(json!({"id": ar.id, "scale": 0.6})).unwrap()),
            yue2_nar_lora: Some(
                serde_json::from_value(json!({"id": nar.id, "scale": 0.8})).unwrap(),
            ),
            ..Default::default()
        };
        let song = state.db.enqueue_prepared(&request, None).unwrap().remove(0);
        let params = state.db.song(&song).unwrap().params;
        assert_eq!(params["lora_adapter"]["yue_stage"], "ar");
        assert_eq!(params["yue2_nar_lora_adapter"]["yue_stage"], "nar");
        assert_eq!(
            crate::lora::yue_adapters(&state.db.root, &models, &selection, &params).unwrap(),
            [
                json!({"name": ar.id, "scale": 0.6}),
                json!({"name": nar.id, "scale": 0.8})
            ]
        );
    }

    #[tokio::test]
    #[ignore = "downloads a pinned public LoRA and requires the local ACE-Step SFT Q8_0 GGUF"]
    async fn installs_and_queues_the_exact_revision() {
        let work = tempfile::tempdir().unwrap();
        let models = work.path().join("models");
        std::fs::create_dir(&models).unwrap();
        let checkpoint = std::env::var_os("MUSIC_LORA_QA_BASE").unwrap();
        let selection = Selection {
            provider: "ace-step".into(),
            synthesis: "acestep-v15-sft-Q8_0.gguf".into(),
            language: "acestep-5Hz-lm-4B-Q8_0.gguf".into(),
        };
        std::os::unix::fs::symlink(checkpoint, models.join(&selection.synthesis)).unwrap();
        let db = Database::open(work.path()).unwrap();
        let mut settings = db.settings().unwrap();
        settings.models_dir = models.to_string_lossy().into_owned();
        settings.setup_complete = true;
        db.save_settings(&settings).unwrap();
        let state = AppState::new(db, work.path().into());
        state.restore_setup().unwrap();
        let choices = hub::search(&state.db.root, "TTS-AGI/acestep-vocals-lora", &selection)
            .await
            .unwrap();
        let sft = choices
            .iter()
            .find(|candidate| candidate.source.directory == "variants/D_sft2b_r128")
            .unwrap();
        let source = Source {
            repository: "TTS-AGI/acestep-vocals-lora".into(),
            revision: "cdc50b6a5a4a384d387dd91adfe47cd10f94aebb".into(),
            directory: "variants/D_sft2b_r128".into(),
            weights: None,
            local: false,
        };
        assert!(sft.supports(&selection));
        let id = source.id();
        let cancel = CancellationToken::new();
        install(&state, &selection, source, &cancel, |_| {})
            .await
            .unwrap();
        let request = GenerateRequest {
            model_selection: Some(selection.clone()),
            prompt: "sparse acoustic jazz trio".into(),
            duration: 10.0,
            seed: 42,
            lora: Some(serde_json::from_value(json!({"id": id, "scale": 0.8})).unwrap()),
            ..Default::default()
        };
        let song = state.db.enqueue_prepared(&request, None).unwrap().remove(0);
        let params = state.db.song(&song).unwrap().params;
        assert_eq!(
            params["lora_adapter"]["source"]["revision"],
            "cdc50b6a5a4a384d387dd91adfe47cd10f94aebb"
        );
        let (adapter, requested) = crate::lora::saved(&state.db.root, &models, &selection, &params)
            .unwrap()
            .unwrap();
        let mut runner = params;
        crate::lora::ace_params(&mut runner, Some((&adapter, &requested)));
        assert_eq!(runner["ace"]["adapter"], id);
        assert_eq!(runner["ace"]["adapter_scale"], 0.8);
        let mut wrong_base = selection;
        wrong_base.synthesis = "acestep-v15-base-Q4_K_M.gguf".into();
        assert!(crate::lora::resolve(&state.db.root, &models, &wrong_base, &requested).is_err());
    }
}
