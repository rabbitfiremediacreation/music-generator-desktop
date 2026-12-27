use super::{
    measure::{create, Progress, Reference},
    store::Entry,
};
use crate::{
    audio_import::AUDIO_EXTENSIONS,
    error::{message, Error, Result},
    state::AppState,
};
use serde::Serialize;
use std::sync::Arc;
use tauri::{ipc::Channel, AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tokio_util::sync::CancellationToken;
use uuid::Uuid;

type Desktop<'a> = State<'a, Arc<AppState>>;

/// A chosen file as the interface knows it.
#[derive(Serialize)]
pub(crate) struct Chosen {
    id: Uuid,
    name: String,
}

#[tauri::command]
pub(crate) fn master_curves(state: Desktop<'_>) -> Result<Vec<Entry>> {
    state.db.master_curves()
}

/// Let the person choose audio files. The interface gets a key and the file name of each, never
/// its path.
#[tauri::command]
pub(crate) async fn pick_master_curve_files(
    app: AppHandle,
    state: Desktop<'_>,
    title: String,
    filter: String,
) -> Result<Vec<Chosen>> {
    let chosen = tauri::async_runtime::spawn_blocking(move || {
        let mut dialog = app
            .dialog()
            .file()
            .set_title(title)
            .add_filter(filter, AUDIO_EXTENSIONS);
        if let Some(window) = app.get_webview_window("main") {
            dialog = dialog.set_parent(&window);
        }
        dialog.blocking_pick_files().unwrap_or_default()
    })
    .await
    .map_err(|_| message("dialog_failed"))?;
    let mut files = state.own_curves.files.lock().unwrap();
    chosen
        .into_iter()
        .map(|file| {
            let path = file.into_path().map_err(|_| message("audio_read"))?;
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let file = Chosen {
                id: Uuid::new_v4(),
                name: name.into(),
            };
            files.insert(file.id, path);
            Ok(file)
        })
        .collect()
}

/// Compute a curve from library songs and chosen files. A newer request stops this one, so does
/// `cancel_master_curve` with the same `request`, even before it begins. The files stay known
/// until it succeeds, so it can be tried again.
#[tauri::command]
pub(crate) async fn create_master_curve(
    state: Desktop<'_>,
    name: String,
    songs: Vec<String>,
    files: Vec<Uuid>,
    request: u64,
    progress: Channel<Progress>,
) -> Result<Entry> {
    let cancel = state.runtime.cancellation();
    let running = &state.own_curves.running;
    if !running.lock().unwrap().begin(request, cancel.clone()) {
        return Err(Error::Cancelled);
    }
    let result = compute(&state, &name, songs, &files, &cancel, progress).await;
    running.lock().unwrap().finish(request);
    if result.is_ok() {
        state.own_curves.release(&files);
    }
    result
}

/// Look up the chosen files and measure everything.
async fn compute(
    state: &AppState,
    name: &str,
    songs: Vec<String>,
    files: &[Uuid],
    cancel: &CancellationToken,
    progress: Channel<Progress>,
) -> Result<Entry> {
    let references = {
        let chosen = state.own_curves.files.lock().unwrap();
        let files = files.iter().map(|key| {
            let path = chosen.get(key).ok_or_else(|| message("audio_read"))?;
            Ok(Reference::File(path.clone()))
        });
        songs
            .into_iter()
            .map(|id| Ok(Reference::Song(id)))
            .chain(files)
            .collect::<Result<Vec<_>>>()?
    };
    create(state, name, &references, cancel, |update| {
        let _ = progress.send(update);
    })
    .await
}

/// Stop request `request`, also before it begins. A newer one stays as it is.
#[tauri::command]
pub(crate) fn cancel_master_curve(state: Desktop<'_>, request: u64) {
    state.own_curves.running.lock().unwrap().cancel(request);
}

/// Forget the paths of chosen files that no curve will come from.
#[tauri::command]
pub(crate) fn release_master_curve_files(state: Desktop<'_>, files: Vec<Uuid>) {
    state.own_curves.release(&files);
}

#[tauri::command]
pub(crate) fn rename_master_curve(state: Desktop<'_>, id: Uuid, name: String) -> Result<()> {
    state.db.rename_master_curve(id, &name)
}

#[tauri::command]
pub(crate) fn delete_master_curve(state: Desktop<'_>, id: Uuid) -> Result<()> {
    state.db.delete_master_curve(id)
}
