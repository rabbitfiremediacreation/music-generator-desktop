use super::{preview, requests, song_tracks, Amount, Options, OwnCurve, Preset, Style, Treatment};
use crate::{
    error::{message, Result},
    state::AppState,
    types::Song,
};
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
    state.master_tracks_changed(&app);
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

/// A passage of the master with `options` next to the original, see `preview::render`. A newer
/// preview cancels this one, so does `cancel_master_preview` with the same `request`.
#[tauri::command]
pub(crate) async fn preview_master(
    state: Desktop<'_>,
    id: String,
    options: Options,
    request: u64,
) -> Result<tauri::ipc::Response> {
    let bytes = preview::preview(&state, &id, options, request).await?;
    Ok(tauri::ipc::Response::new(bytes))
}

/// Stop preparing preview `request`, also before it begins. A finished or replaced preview stays
/// as it is.
#[tauri::command]
pub(crate) fn cancel_master_preview(state: Desktop<'_>, request: u64) {
    preview::cancel(&state, request);
}

/// The proposal for each separated track, or `None` while the song has no separated tracks.
/// Without a style or an own curve the app detects the style from the song. A strength above 100 % is refused.
#[tauri::command]
pub(crate) async fn propose_master(
    state: Desktop<'_>,
    id: String,
    preset: Preset,
    style: Option<Style>,
    curve: Option<OwnCurve>,
    style_amount: Option<Amount>,
) -> Result<Option<Treatment>> {
    let options = state.db.resolve_curve(Options {
        preset,
        style,
        curve,
        style_amount: style_amount.unwrap_or_default(),
        ..Options::default()
    })?;
    if !options.valid() {
        return Err(message("stem_parameters"));
    }
    song_tracks::proposals(&state, &id, options).await
}

/// The style the app detects from the style, prompt and caption of the song.
#[tauri::command]
pub(crate) fn master_style(state: Desktop<'_>, id: String) -> Result<Style> {
    Ok(Style::of(&state.db.song(&id)?))
}
