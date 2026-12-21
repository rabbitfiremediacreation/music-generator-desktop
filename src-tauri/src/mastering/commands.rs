use super::{preview, requests, song_tracks, Options, Preset, Treatment};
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

/// A passage of the master with `options` next to the original, see `preview::render`.
#[tauri::command]
pub(crate) async fn preview_master(
    state: Desktop<'_>,
    id: String,
    options: Options,
) -> Result<tauri::ipc::Response> {
    let bytes = preview::preview(&state, &id, options).await?;
    Ok(tauri::ipc::Response::new(bytes))
}

/// The proposal for each separated track, or `None` while the song has no separated tracks.
#[tauri::command]
pub(crate) async fn propose_master(
    state: Desktop<'_>,
    id: String,
    preset: Preset,
) -> Result<Option<Treatment>> {
    song_tracks::proposals(&state, &id, preset).await
}
