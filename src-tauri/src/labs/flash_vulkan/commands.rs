use super::{report, runtime, selection, Check, MAX_SECONDS};
use crate::{
    catalog::{self, Selection},
    download::{DownloadProgress, ProgressEvents},
    error::{message, Result},
    state::AppState,
    verification::ModelVerifier,
};
use serde::Serialize;
use std::{path::Path, sync::Arc};
use tauri::{AppHandle, Emitter, State};
use tokio_util::sync::CancellationToken;

/// What the Labs dialog shows. It contains no paths.
#[derive(Debug, Serialize)]
pub(crate) struct Status {
    /// Goes into the request of a song and into the cancellation of a download.
    selection: Selection,
    engine_revision: String,
    /// Why this computer cannot use the feature yet, such as a missing engine or license decision.
    unavailable_reason: Option<String>,
    models_ready: bool,
    total_bytes: u64,
    missing_bytes: u64,
    free_bytes: Option<u64>,
    max_seconds: u32,
}

/// `None` hides the feature in builds and on computers that do not offer it.
pub(super) fn status(state: &AppState) -> Result<Option<Status>> {
    if !crate::labs::offered() {
        return Ok(None);
    }
    let selection = selection();
    let folder = state.db.settings()?.models_dir;
    let folder = Path::new(&folder);
    let models = catalog::required(&selection)?;
    let runtime_state = catalog::ensure_runtime(&selection, &state.resources, &state.db.root);
    Ok(Some(Status {
        engine_revision: runtime().revision,
        unavailable_reason: runtime_state.err().map(|error| error.to_string()),
        models_ready: catalog::cached(&selection, folder, &ModelVerifier::open(&state.db.root))?,
        total_bytes: models.iter().map(|model| model.estimated_bytes).sum(),
        missing_bytes: catalog::missing_bytes(folder, &models),
        free_bytes: fs2::available_space(folder).ok(),
        max_seconds: MAX_SECONDS,
        selection,
    }))
}

#[tauri::command]
pub(crate) async fn labs_flash_vulkan_status(
    state: State<'_, Arc<AppState>>,
) -> Result<Option<Status>> {
    let state = state.inner().clone();
    tokio::task::spawn_blocking(move || status(&state))
        .await
        .map_err(|error| message(error.to_string()))?
}

/// Report of the latest run, exactly as testers copy it.
#[tauri::command]
pub(crate) fn labs_flash_vulkan_report(state: State<'_, Arc<AppState>>) -> Option<String> {
    report::latest(&state.db.root)
}

/// Download or verify the official weights. The active model stays as it is.
#[tauri::command]
pub(crate) async fn labs_flash_vulkan_download(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
) -> Result<()> {
    let progress = ProgressEvents::new(&app, "model-download-progress");
    let outcome = download(&state, |update| progress.report(update)).await;
    drop(progress);
    let _ = app.emit("models-changed", ());
    outcome
}

/// The engine checks the graphics card first, so an unsuitable one does not cost gigabytes.
pub(super) async fn download(
    state: &AppState,
    progress: impl Fn(DownloadProgress) + Sync,
) -> Result<()> {
    let selection = selection();
    crate::labs::ensure_enabled(&state.db.settings()?, &selection)?;
    catalog::ensure_runtime(&selection, &state.resources, &state.db.root)?;
    let key = serde_json::to_string(&selection)?;
    let transfer = state.runtime.transfer("models", &key)?;
    let cancel = transfer.cancellation();
    let runtime = runtime();
    Check {
        executable: &runtime.executable(&state.resources),
        revision: &runtime.revision,
        data_root: &state.db.root,
        permission: &|| crate::labs::ensure_still_allowed(&state.db, &selection),
    }
    .run(&cancel)
    .await?;
    fetch(state, &cancel, progress).await
}

/// Get the weights. Settings are read here, because the switch can go off during the check.
pub(super) async fn fetch(
    state: &AppState,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress) + Sync,
) -> Result<()> {
    catalog::prepare_profile(
        &catalog::catalog(),
        &state.db,
        &state.db.settings()?,
        &selection(),
        cancel,
        progress,
    )
    .await
}
