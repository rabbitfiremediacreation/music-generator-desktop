use super::{requests, Options};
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
    requests::start(&state, &id, options)?;
    state.changed(&app);
    Ok(())
}

#[tauri::command]
pub(crate) fn cancel_master(state: Desktop<'_>, app: AppHandle, id: String) -> Result<bool> {
    let cancelled = requests::cancel(&state, &id)?;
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
    requests::remove(&state, &id, &master)?;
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
    requests::select(&state, &id, master)?;
    state.changed(&app);
    state.db.song(&id)
}
