use super::{separation, Options};
use crate::{error::Result, state::AppState, types::Song};
use std::sync::Arc;
use tauri::{AppHandle, State};

type Desktop<'a> = State<'a, Arc<AppState>>;

/// Queue a master for the file the song uses now.
#[tauri::command]
pub(crate) fn master_song(
    state: Desktop<'_>,
    app: AppHandle,
    id: String,
    options: Options,
) -> Result<()> {
    state
        .runtime
        .enqueue(|| state.db.enqueue_master(&id, options))?;
    state.changed(&app);
    Ok(())
}

#[tauri::command]
pub(crate) fn cancel_master(state: Desktop<'_>, app: AppHandle, id: String) -> Result<bool> {
    let cancelled = state
        .runtime
        .cancel_song(&id, || state.db.cancel_master(&id))?;
    state.changed(&app);
    Ok(cancelled)
}

#[tauri::command]
pub(crate) fn remove_master(
    state: Desktop<'_>,
    app: AppHandle,
    id: String,
    master: String,
) -> Result<Song> {
    state.runtime.update_preferences(|| {
        state.db.remove_master(&id, &master)?;
        separation::discard_unused(&state.db)
    })?;
    state.changed(&app);
    state.db.song(&id)
}

/// Choose whether playback and export use the master or the original.
#[tauri::command]
pub(crate) fn select_master(
    state: Desktop<'_>,
    app: AppHandle,
    id: String,
    master: bool,
) -> Result<Song> {
    state
        .runtime
        .update_preferences(|| state.db.select_master(&id, master))?;
    state.changed(&app);
    state.db.song(&id)
}
