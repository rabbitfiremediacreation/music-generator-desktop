use super::{base, convert, engine_ready, ensure_available, library, supported, Overview, Request};
use crate::{
    download::ProgressEvents,
    error::{message, Result},
    runtime::{JobProgress, OperationKind},
    state::AppState,
    stems::{desktop::transfer, layer::Layer, model_layer::blocking},
};
use std::{path::PathBuf, sync::Arc};
use tauri::{ipc::Channel, AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

type Desktop<'a> = State<'a, Arc<AppState>>;

/// Key of the base model among the transfers that `stem_pause_transfer` can stop.
const BASE_TRANSFER: &str = "rvc-base";

#[tauri::command]
pub fn stem_voices(state: Desktop<'_>) -> Result<Overview> {
    Ok(Overview {
        supported: supported(),
        engine_ready: engine_ready(&state),
        base_installed: base::installed(&state)?,
        base_installing: state.runtime.is_transferring("stems", BASE_TRANSFER),
        base_bytes: base::bytes(),
        voices: library::list(&state.db.root)?,
    })
}

#[tauri::command]
pub async fn stem_voice_install_base(state: Desktop<'_>, app: AppHandle) -> Result<()> {
    ensure_available(&state)?;
    let result = transfer(&state, &app, BASE_TRANSFER, async |cancel| {
        let events = ProgressEvents::new(&app, "voice-base-download-progress");
        base::install(&state, &cancel, |progress| events.report(progress)).await
    })
    .await;
    let _ = app.emit("stem-models-changed", ());
    result
}

/// Let the user pick the files of one voice. `None` means that they closed the dialog.
#[tauri::command]
pub async fn stem_voice_import(
    state: Desktop<'_>,
    app: AppHandle,
    title: String,
    request: library::Import,
) -> Result<Option<library::Voice>> {
    ensure_available(&state)?;
    request.validate()?;
    let state = Arc::clone(&state);
    blocking(move || {
        let Some(picked) = pick_files(&app, title)? else {
            return Ok(None);
        };
        let _operation = state.runtime.try_begin(OperationKind::Import)?;
        library::import(&state.db.root, &request, &picked).map(Some)
    })
    .await
}

fn pick_files(app: &AppHandle, title: String) -> Result<Option<Vec<PathBuf>>> {
    let mut dialog = app
        .dialog()
        .file()
        .set_title(title)
        .add_filter("RVC", &["pth", "index"]);
    if let Some(window) = app.get_webview_window("main") {
        dialog = dialog.set_parent(&window);
    }
    dialog
        .blocking_pick_files()
        .map(|files| {
            files
                .into_iter()
                .map(|file| file.into_path().map_err(|_| message("stem_voice_files")))
                .collect()
        })
        .transpose()
}

#[tauri::command]
pub fn stem_voice_remove(state: Desktop<'_>, id: String) -> Result<()> {
    let _operation = state.runtime.try_begin(OperationKind::Models)?;
    library::remove(&state.db.root, &id)
}

#[tauri::command]
pub async fn stem_voice_convert(
    state: Desktop<'_>,
    app: AppHandle,
    id: String,
    request: Request,
    progress: Channel<JobProgress>,
) -> Result<Layer> {
    let operation = state.runtime.try_begin(OperationKind::StemGeneration)?;
    let result = convert(state.inner(), &id, request, &operation, |update| {
        state.work_changed(&app);
        let _ = progress.send(update);
    })
    .await;
    drop(operation);
    if result.is_ok() {
        state.changed(&app);
    } else {
        state.work_changed(&app);
    }
    result
}
