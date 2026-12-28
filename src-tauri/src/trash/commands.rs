//! The trash as the desktop app uses it. Agents and phones can neither look into it nor empty it.
use super::TrashedSong;
use crate::{
    error::{message, Result},
    state::AppState,
};
use std::sync::Arc;
use tauri::{AppHandle, State};

/// Change the library away from the interface thread, then tell every window.
async fn change(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    action: impl FnOnce(&AppState) -> Result<()> + Send + 'static,
) -> Result<()> {
    let state = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let result = state.runtime.update_preferences(|| action(&state));
        state.changed(&app);
        result
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

#[tauri::command]
pub fn list_trash(state: State<'_, Arc<AppState>>) -> Result<Vec<TrashedSong>> {
    state.db.trash()
}

#[tauri::command]
pub async fn delete_song(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    id: String,
) -> Result<()> {
    change(state, app, move |state| state.db.trash_song(&id)).await
}

#[tauri::command]
pub async fn restore_song(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    id: String,
) -> Result<()> {
    change(state, app, move |state| state.db.restore_song(&id)).await
}

/// Permanently delete the given songs. The app names the songs it showed, so one that was deleted
/// after the confirmation stays in the trash.
#[tauri::command]
pub async fn purge_songs(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    ids: Vec<String>,
) -> Result<()> {
    change(state, app, move |state| state.db.purge_songs(&ids)).await
}
