use super::{
    super::{
        models::{self, Status},
        report, LabsEngine,
    },
    report::Details,
    runtime, Check, LanguageModel,
};
use crate::{
    download::{DownloadProgress, ProgressEvents},
    error::{message, Result},
    state::AppState,
};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

#[tauri::command(rename_all = "snake_case")]
pub(crate) async fn labs_flash_vulkan_status(
    state: State<'_, Arc<AppState>>,
    language_model: LanguageModel,
) -> Result<Option<Status>> {
    let state = state.inner().clone();
    tokio::task::spawn_blocking(move || models::status(&state, language_model.selection()))
        .await
        .map_err(|error| message(error.to_string()))?
}

/// Report of the latest run, exactly as testers copy it.
#[tauri::command]
pub(crate) fn labs_flash_vulkan_report(state: State<'_, Arc<AppState>>) -> Option<String> {
    report::latest::<Details>(LabsEngine::FlashVulkan, &state.db.root)
}

/// Download or verify the official weights. The active model stays as it is.
#[tauri::command(rename_all = "snake_case")]
pub(crate) async fn labs_flash_vulkan_download(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    language_model: LanguageModel,
) -> Result<()> {
    let progress = ProgressEvents::new(&app, "model-download-progress");
    let outcome = download(&state, language_model, |update| progress.report(update)).await;
    drop(progress);
    let _ = app.emit("models-changed", ());
    outcome
}

/// The engine checks the graphics card first, so an unsuitable one does not cost gigabytes.
pub(super) async fn download(
    state: &AppState,
    language_model: LanguageModel,
    progress: impl Fn(DownloadProgress) + Sync,
) -> Result<()> {
    let selection = language_model.selection();
    models::ensure_downloadable(state, &selection)?;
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
    models::fetch(state, &selection, &cancel, progress).await
}
