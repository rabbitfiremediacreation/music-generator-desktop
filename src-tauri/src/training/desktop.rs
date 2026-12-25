//! Commands of the desktop interface. Phones and agents have no access to datasets.
use super::{
    comparison,
    dataset::{ClipChange, Dataset, DatasetChange, RecordingChange, Summary},
    files::{recordings_in, Chosen},
    import, jobs, recordings,
};
use crate::{
    audio_decode::blocking,
    audio_import::AUDIO_EXTENSIONS,
    error::{message, Result},
    state::AppState,
};
use serde::Serialize;
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use uuid::Uuid;

type Desktop<'a> = State<'a, Arc<AppState>>;

#[tauri::command]
pub fn training_datasets(state: Desktop<'_>) -> Result<Vec<Summary>> {
    state.db.training_datasets()
}

#[tauri::command]
pub fn training_dataset(state: Desktop<'_>, id: String) -> Result<Dataset> {
    state.db.training_dataset(&id)
}

#[tauri::command]
pub fn training_create_dataset(state: Desktop<'_>, name: String) -> Result<String> {
    state.db.create_training_dataset(&name)
}

#[tauri::command]
pub fn training_update_dataset(
    state: Desktop<'_>,
    id: String,
    change: DatasetChange,
) -> Result<()> {
    state.db.update_training_dataset(&id, &change)
}

#[tauri::command]
pub async fn training_delete_dataset(state: Desktop<'_>, id: String) -> Result<()> {
    let unused = state.db.delete_training_dataset(&id)?;
    comparison::abandon(&state, &unused.samples);
    jobs::delete_folders(&state, unused.jobs).await?;
    remove_copies(&state, unused.recordings).await
}

/// Let the user choose audio files, or a folder whose recordings are all taken. Gives `None` if
/// the dialog was closed.
#[tauri::command]
pub async fn training_pick(
    app: AppHandle,
    state: Desktop<'_>,
    title: String,
    filter: String,
    folder: bool,
) -> Result<Option<Vec<Chosen>>> {
    let paths = blocking(move || {
        let mut dialog = app.dialog().file().set_title(title);
        if let Some(window) = app.get_webview_window("main") {
            dialog = dialog.set_parent(&window);
        }
        if folder {
            let folder = dialog.blocking_pick_folder();
            let folder = folder.map(|folder| folder.into_path()).transpose();
            let folder = folder.map_err(|_| message("audio_read"))?;
            return folder.map(|folder| recordings_in(&folder)).transpose();
        }
        let files = dialog
            .add_filter(filter, AUDIO_EXTENSIONS)
            .blocking_pick_files();
        let paths = files.map(|files| files.into_iter().map(|file| file.into_path()).collect());
        paths.transpose().map_err(|_| message("audio_read"))
    })
    .await?;
    Ok(paths.map(|paths| state.training_files.replace(paths)))
}

#[tauri::command]
pub async fn training_import_file(state: Desktop<'_>, dataset: String, file: Uuid) -> Result<()> {
    let path = state.training_files.take(file)?;
    import::file(&state, &dataset, &path).await
}

#[tauri::command]
pub async fn training_import_song(state: Desktop<'_>, dataset: String, song: String) -> Result<()> {
    import::song(&state, &dataset, &song).await
}

#[tauri::command]
pub fn training_update_recording(
    state: Desktop<'_>,
    id: String,
    change: RecordingChange,
) -> Result<()> {
    state.db.update_training_recording(&id, &change)
}

#[tauri::command]
pub async fn training_remove_recording(state: Desktop<'_>, id: String) -> Result<()> {
    state.db.remove_training_recording(&id)?;
    remove_copies(&state, vec![id]).await
}

#[derive(Serialize)]
pub struct RecordingAudio {
    path: String,
    peaks: Vec<f32>,
}

#[tauri::command]
pub fn training_recording_audio(
    state: Desktop<'_>,
    app: AppHandle,
    id: String,
) -> Result<RecordingAudio> {
    let peaks = state.db.training_peaks(&id)?;
    let path = import::audio(&state.db.root, &id)?;
    app.asset_protocol_scope()
        .allow_file(&path)
        .map_err(|_| message("training_audio_missing"))?;
    Ok(RecordingAudio {
        path: path.to_string_lossy().into(),
        peaks,
    })
}

#[tauri::command]
pub fn training_add_clip(state: Desktop<'_>, recording: String) -> Result<()> {
    state.db.add_training_clip(&recording)
}

#[tauri::command]
pub fn training_update_clip(state: Desktop<'_>, id: String, change: ClipChange) -> Result<()> {
    state.db.update_training_clip(&id, &change)
}

#[tauri::command]
pub fn training_remove_clip(state: Desktop<'_>, id: String) -> Result<()> {
    state.db.remove_training_clip(&id)
}

#[tauri::command]
pub fn training_split_clip(state: Desktop<'_>, id: String, seconds: f64) -> Result<()> {
    state.db.split_training_clip(&id, seconds)
}

/// Delete the copies of recordings the database no longer knows. What a program still holds open
/// goes at the next start.
async fn remove_copies(state: &AppState, ids: Vec<String>) -> Result<()> {
    let root = recordings(&state.db.root);
    blocking(move || {
        for id in ids {
            if let Err(error) = std::fs::remove_dir_all(root.join(&id)) {
                tracing::warn!(%error, "Could not remove a training recording");
            }
        }
        Ok(())
    })
    .await
}
