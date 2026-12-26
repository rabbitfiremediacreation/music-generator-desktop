use super::model::{self, Manifest};
use crate::{
    download::{self, DownloadProgress, ProgressEvents},
    error::{message, Error, Result},
    runtime::OperationKind,
    state::AppState,
    verification::ModelVerifier,
};
use std::{path::Path, sync::Arc};
use tauri::{AppHandle, Emitter, State};
use tokio_util::sync::CancellationToken;

#[tauri::command]
pub async fn download_vision_model(state: State<'_, Arc<AppState>>, app: AppHandle) -> Result<()> {
    let transfer = state.runtime.transfer("models", model::FOLDER)?;
    let progress = ProgressEvents::new(&app, "vision-download-progress");
    let result = install(
        &state,
        &model::manifest(),
        &transfer.cancellation(),
        |update| {
            progress.report(update);
        },
    )
    .await;
    drop(progress);
    drop(transfer);
    let _ = app.emit("models-changed", ());
    result
}

#[tauri::command]
pub fn disable_vision_model(state: State<'_, Arc<AppState>>, app: AppHandle) -> Result<()> {
    let operation = state.runtime.try_begin(OperationKind::Models)?;
    state.db.set_vision_enabled(false)?;
    drop(operation);
    let _ = app.emit("models-changed", ());
    Ok(())
}

/// Verify both assets before granting consent. Retries reuse complete files and partial downloads.
pub(super) async fn install(
    state: &AppState,
    pin: &Manifest,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress),
) -> Result<()> {
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    let settings = state.db.settings()?;
    if !settings.setup_complete {
        return Err(message("Complete the first-run assistant first"));
    }
    let root = Path::new(&settings.models_dir).join(model::FOLDER);
    pin.check_paths(&root)?;
    let mut verifier = ModelVerifier::open(&state.db.root);
    let status = pin.status(&settings, &state.resources, &verifier);
    if !status.runtime_available {
        return Err(message("vision_runtime_missing"));
    }
    if status.download_bytes > 0 {
        tokio::fs::create_dir_all(&root).await?;
        download::ensure_space(&root, status.download_bytes + 64 * 1024 * 1024)?;
    }
    let client = download::client()?;
    download::announce(&root, pin.files(), &verifier, &progress);
    for model in pin.files() {
        let url = format!(
            "https://huggingface.co/{}/resolve/{}/{}",
            pin.repository, pin.revision, model.file
        );
        download::fetch(
            || crate::hugging_face_token::get(&client, &url, &state.db.root),
            Some(model.estimated_bytes),
            &root,
            model,
            &mut verifier,
            cancel,
            &progress,
        )
        .await?;
    }
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    if !pin.status(&settings, &state.resources, &verifier).verified {
        return Err(message("vision_not_verified"));
    }
    state.db.set_vision_enabled(true)
}
