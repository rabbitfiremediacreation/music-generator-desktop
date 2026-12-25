use super::Request;
use crate::{
    error::{message, Result},
    folder_move::Preview,
    state::AppState,
    types::Settings,
};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

/// Report how many files a move to `media_dir` would transfer. Empty means the data folder.
#[tauri::command]
pub(crate) async fn preview_media_folder(
    state: State<'_, Arc<AppState>>,
    media_dir: String,
) -> Result<Preview> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || super::preview(&state, &media_dir))
        .await
        .map_err(|error| message(error.to_string()))?
}

/// Move the media files into a folder the user picked natively, or back into the data folder.
#[tauri::command]
pub(crate) async fn change_media_folder(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    request: Request,
) -> Result<Settings> {
    state
        .folder_grants
        .ensure_field(&state.db, Some(request.media_dir.trim()))?;
    let events = app.clone();
    let settings = super::change(
        state.inner().clone(),
        request,
        crate::sandbox::remember,
        move |progress| {
            let _ = events.emit("media-folder-progress", progress);
        },
    )
    .await?;
    let _ = app.emit("settings-changed", ());
    Ok(settings)
}
