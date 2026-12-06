use super::{
    checked, directory, hub, read, tensors, Source, CONFIG, MANIFEST, MODEL_FOLDER, STAGING_FOLDER,
    WEIGHTS,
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
    let (adapter, config) = tokio::select! {
        _ = cancel.cancelled() => return Err(Error::Cancelled),
        result = hub::pinned(&state.db.root, source) => result?,
    };
    if !adapter.supports(selection) {
        return Err(message("lora_incompatible"));
    }
    let settings = state.db.settings()?;
    let models = Path::new(&settings.models_dir);
    let target = directory(models, MODEL_FOLDER, &adapter.id)?;
    let mut verifier = ModelVerifier::open(&state.db.root);
    if target.exists() {
        return if read(models, &adapter.id)?.verified(&target, &verifier) {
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
    let url = adapter.source.file_url(WEIGHTS);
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
    tensors::read_pairs(&path)?;
    let configuration = staging.join(CONFIG);
    crate::paths::write_private(&configuration, &config)?;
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
mod tests {
    use super::*;
    use crate::{db::Database, types::GenerateRequest};
    use serde_json::json;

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
        let choices = hub::search(&state.db.root, "TTS-AGI/acestep-vocals-lora")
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
