use super::{
    super::{
        models::{self, Status},
        report as labs_report, LabsEngine,
    },
    report::Details,
    runtime, Check, Quantization,
};
use crate::{
    download::{DownloadProgress, ProgressEvents},
    error::{message, Result},
    state::AppState,
};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
pub(crate) async fn labs_acemusic_cpp_status(
    state: State<'_, Arc<AppState>>,
    quantization: Quantization,
) -> Result<Option<Status>> {
    let state = state.inner().clone();
    tokio::task::spawn_blocking(move || models::status(&state, quantization.selection()))
        .await
        .map_err(|error| message(error.to_string()))?
}

/// Report of the latest run, exactly as testers copy it.
#[tauri::command]
pub(crate) fn labs_acemusic_cpp_report(state: State<'_, Arc<AppState>>) -> Option<String> {
    labs_report::latest::<Details>(LabsEngine::AcemusicCpp, &state.db.root)
}

/// Download or verify the converted weights. The active model stays as it is.
#[tauri::command]
pub(crate) async fn labs_acemusic_cpp_download(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    quantization: Quantization,
) -> Result<()> {
    let progress = ProgressEvents::new(&app, "model-download-progress");
    let outcome = download(&state, quantization, |update| progress.report(update)).await;
    drop(progress);
    let _ = app.emit("models-changed", ());
    outcome
}

/// The engine looks for a graphics card first, so a computer without one does not cost gigabytes.
pub(super) async fn download(
    state: &AppState,
    quantization: Quantization,
    progress: impl Fn(DownloadProgress) + Sync,
) -> Result<()> {
    let selection = quantization.selection();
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
