use super::{kit, midi, AuditionRequest, Detection, Hit, Kit, Session};
use crate::{
    error::{message, Result},
    runtime::OperationKind,
    state::AppState,
    stems::{jobs, layer::Layer, model::RATE},
};
use std::{path::PathBuf, sync::Arc};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::{DialogExt, FileDialogBuilder};

type Desktop<'a> = State<'a, Arc<AppState>>;

async fn blocking<T: Send + 'static>(
    run: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(run)
        .await
        .map_err(|_| message("stem_drum_failed"))?
}

fn dialog(app: &AppHandle, title: String) -> FileDialogBuilder<tauri::Wry> {
    let mut dialog = app.dialog().file().set_title(title);
    if let Some(window) = app.get_webview_window("main") {
        dialog = dialog.set_parent(&window);
    }
    dialog
}

fn chosen(path: Option<tauri_plugin_dialog::FilePath>) -> Result<Option<PathBuf>> {
    path.map(|file| file.into_path().map_err(|_| message("path_access")))
        .transpose()
}

#[tauri::command]
pub async fn stem_drum_detect(
    state: Desktop<'_>,
    id: String,
    role: String,
    detection: Detection,
) -> Result<Vec<Hit>> {
    let state = state.inner().clone();
    let cancel = state.runtime.cancellation();
    blocking(move || super::detect(&state, &id, &role, &detection, &cancel)).await
}

#[tauri::command]
pub async fn stem_drum_audition(
    state: Desktop<'_>,
    id: String,
    request: AuditionRequest,
) -> Result<tauri::ipc::Response> {
    let state = state.inner().clone();
    let cancel = state.runtime.cancellation();
    blocking(move || super::audition(&state, &id, request, &cancel))
        .await
        .map(tauri::ipc::Response::new)
}

#[tauri::command]
pub async fn stem_drum_apply(state: Desktop<'_>, id: String, session: Session) -> Result<Layer> {
    let state = state.inner().clone();
    blocking(move || {
        let operation = state.runtime.try_begin(OperationKind::Import)?;
        super::apply(&state, &id, session, &operation.cancellation())
    })
    .await
}

#[tauri::command]
pub async fn stem_drum_session(
    state: Desktop<'_>,
    id: String,
    role: String,
) -> Result<Option<Session>> {
    let state = state.inner().clone();
    blocking(move || super::session(&state, &id, &role)).await
}

#[tauri::command]
pub async fn stem_drum_kits(state: Desktop<'_>) -> Result<Vec<Kit>> {
    let root = state.db.root.clone();
    blocking(move || kit::list(&root)).await
}

#[tauri::command]
pub async fn stem_drum_save_kit(state: Desktop<'_>, kit: Kit) -> Result<Kit> {
    let root = state.db.root.clone();
    blocking(move || kit::save(&root, kit)).await
}

/// Let people pick a WAV one-shot and return its content digest for a pad.
#[tauri::command]
pub async fn stem_drum_pick_sample(
    state: Desktop<'_>,
    app: AppHandle,
    title: String,
) -> Result<Option<String>> {
    let root = state.db.root.clone();
    blocking(move || {
        let Some(path) = chosen(
            dialog(&app, title)
                .add_filter("WAV", &["wav", "wave"])
                .blocking_pick_file(),
        )?
        else {
            return Ok(None);
        };
        kit::import_sample(&root, &path).map(Some)
    })
    .await
}

#[tauri::command]
pub async fn stem_drum_export_midi(app: AppHandle, title: String, hits: Vec<Hit>) -> Result<bool> {
    blocking(move || {
        let bytes = midi::export(&hits, RATE)?;
        let Some(path) = chosen(
            dialog(&app, title)
                .add_filter("MIDI", &["mid", "midi"])
                .set_file_name("drums.mid")
                .blocking_save_file(),
        )?
        else {
            return Ok(false);
        };
        std::fs::write(path, bytes)?;
        Ok(true)
    })
    .await
}

#[tauri::command]
pub async fn stem_drum_import_midi(
    state: Desktop<'_>,
    app: AppHandle,
    id: String,
    title: String,
) -> Result<Option<Vec<Hit>>> {
    let state = state.inner().clone();
    blocking(move || {
        let frames = jobs::get(&state, &id)?.complete()?.frames;
        let Some(path) = chosen(
            dialog(&app, title)
                .add_filter("MIDI", &["mid", "midi"])
                .blocking_pick_file(),
        )?
        else {
            return Ok(None);
        };
        if std::fs::metadata(&path)?.len() > 4 * 1024 * 1024 {
            return Err(message("stem_drum_midi_invalid"));
        }
        midi::import(&std::fs::read(path)?, RATE, frames).map(Some)
    })
    .await
}
