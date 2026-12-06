use super::{directory, hub, install, read, Adapter, Source, MODEL_FOLDER};
use crate::{
    catalog::Selection,
    error::{message, Result},
    runtime::OperationKind,
    state::AppState,
};
use std::{path::Path, sync::Arc};
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
pub(crate) async fn search_loras(
    state: State<'_, Arc<AppState>>,
    query: String,
    selection: Selection,
) -> Result<Vec<Adapter>> {
    hub::search(&state.db.root, &query, &selection.provider).await
}

#[tauri::command]
pub(crate) async fn install_lora(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    selection: Selection,
    source: Source,
) -> Result<()> {
    let transfer = state.runtime.transfer("lora", &source.id())?;
    let progress = crate::download::ProgressEvents::new(&app, "lora-download-progress");
    let result = install::install(
        &state,
        &selection,
        source,
        &transfer.cancellation(),
        |update| progress.report(update),
    )
    .await;
    drop(transfer);
    drop(progress);
    let _ = app.emit("models-changed", ());
    state.changed(&app);
    result
}

#[tauri::command]
pub(crate) fn remove_lora(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    id: String,
) -> Result<()> {
    let _operation = state.runtime.try_begin(OperationKind::Models)?;
    let settings = state.db.settings()?;
    let models = Path::new(&settings.models_dir);
    read(models, &id)?;
    let referenced: bool = state.db.lock().query_row(
        "SELECT EXISTS(SELECT 1 FROM songs WHERE status IN ('queued','running') AND
             (json_extract(params,'$.lora.id')=?1 OR json_extract(params,'$.yue2_nar_lora.id')=?1))",
        [&id], |row| row.get(0),
    )?;
    if referenced {
        return Err(message("lora_in_use"));
    }
    let target = directory(models, MODEL_FOLDER, &id)?;
    let trash = tempfile::Builder::new()
        .prefix(".remove-")
        .tempdir_in(models.join(MODEL_FOLDER))?;
    std::fs::rename(target, trash.path().join("adapter"))?;
    state.refresh_engine_models();
    let _ = app.emit("models-changed", ());
    Ok(())
}
