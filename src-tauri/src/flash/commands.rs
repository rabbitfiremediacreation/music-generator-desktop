use super::{
    consent, live,
    retake::{continuation, Continuation},
    runtime,
    score::{self, LeadSheet, Part, Position, Score, Sheet},
    Layout, PROVIDER,
};
use crate::{
    download::ProgressEvents,
    error::{message, Result},
    renditions,
    runtime::OperationKind,
    state::AppState,
    types::Song,
};
use serde_json::{json, Value};
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

type Desktop<'a> = State<'a, Arc<AppState>>;

const TRANSFER: (&str, &str) = ("flash", "runtime");

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| message(error.to_string()))?
}

#[tauri::command]
pub(crate) fn flash_terms(state: Desktop<'_>) -> consent::Terms {
    consent::terms(&Layout::new(&state.db.root))
}

/// The dialog returns the hash of the text it displayed; nothing else can create a consent.
#[tauri::command]
pub(crate) fn flash_accept_terms(
    state: Desktop<'_>,
    app: AppHandle,
    sha256: String,
) -> Result<consent::Terms> {
    let layout = Layout::new(&state.db.root);
    consent::accept(&layout, &sha256)?;
    let _ = app.emit("models-changed", ());
    Ok(consent::terms(&layout))
}

#[tauri::command]
pub(crate) async fn flash_reset_consent(state: Desktop<'_>, app: AppHandle) -> Result<()> {
    let operation = state.runtime.try_begin(OperationKind::Models)?;
    let state = state.inner().clone();
    blocking(move || {
        let _operation = operation;
        state.flash.stop();
        consent::reset(&Layout::new(&state.db.root))
    })
    .await?;
    let _ = app.emit("models-changed", ());
    Ok(())
}

#[tauri::command]
pub(crate) async fn flash_status(state: Desktop<'_>) -> Result<Value> {
    let state = state.inner().clone();
    blocking(move || {
        let data = &state.db.root;
        let layout = Layout::for_library(&state.db)?;
        let unsupported = runtime::ensure_supported().err();
        Ok(json!({
            "installed": runtime::installed(data),
            "update_available": !runtime::installed(data) && runtime::has_other_version(data),
            "installing": state.runtime.is_transferring(TRANSFER.0, TRANSFER.1),
            "running": state.flash.service.is_running(),
            "unsupported_reason": unsupported.map(|error| error.to_string()),
            "components": runtime::components(),
            "runtime_bytes": runtime::bytes(data),
            "sessions_bytes": runtime::folder_bytes(&layout.sessions())
                + runtime::folder_bytes(&layout.native_sessions()),
            "free_bytes": fs2::available_space(data).ok(),
            "folders": layout.folders(),
        }))
    })
    .await
}

#[tauri::command]
pub(crate) async fn flash_install_runtime(
    state: Desktop<'_>,
    app: AppHandle,
    repair: bool,
) -> Result<()> {
    if repair {
        while_unused(&state, |state| runtime::discard(&state.db.root)).await?;
    }
    let state = state.inner().clone();
    let transfer = state.runtime.transfer(TRANSFER.0, TRANSFER.1)?;
    let cancel = transfer.cancellation();
    // Spawned, so closing the settings page does not abandon a half-finished installation.
    tokio::spawn(async move {
        let progress = ProgressEvents::new(&app, "flash-install-progress");
        let report = |update| progress.report(update);
        let result = runtime::install(&state.db.root, &cancel, report).await;
        drop(progress);
        drop(transfer);
        let _ = app.emit("models-changed", ());
        result
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

#[tauri::command]
pub(crate) async fn flash_verify_runtime(state: Desktop<'_>) -> Result<()> {
    consent::ensure(PROVIDER, &state.db.root)?;
    let transfer = state.runtime.transfer(TRANSFER.0, TRANSFER.1)?;
    runtime::verify(&state.db.root, &transfer.cancellation()).await
}

#[tauri::command]
pub(crate) async fn flash_remove_runtime(state: Desktop<'_>, app: AppHandle) -> Result<()> {
    while_unused(&state, |state| runtime::remove(&state.db.root)).await?;
    let _ = app.emit("models-changed", ());
    Ok(())
}

#[tauri::command]
pub(crate) async fn flash_clear_sessions(state: Desktop<'_>) -> Result<()> {
    while_unused(&state, |state| {
        runtime::clear_sessions(&Layout::for_library(&state.db)?)
    })
    .await
}

/// Render a finished song again with another number of steps.
#[tauri::command]
pub(crate) fn flash_rerender(
    state: Desktop<'_>,
    app: AppHandle,
    id: String,
    steps: u32,
) -> Result<()> {
    crate::admission::rerender(&state, &id, steps)?;
    state.changed(&app);
    Ok(())
}

#[tauri::command]
pub(crate) fn flash_cancel_rerender(
    state: Desktop<'_>,
    app: AppHandle,
    id: String,
) -> Result<bool> {
    let cancelled = renditions::cancel(&state, &id)?;
    state.changed(&app);
    Ok(cancelled)
}

/// Choose the rendition that playback and everything made from the song use.
#[tauri::command]
pub(crate) fn flash_select_quality(
    state: Desktop<'_>,
    app: AppHandle,
    id: String,
    steps: u32,
) -> Result<Song> {
    renditions::select(&state, &id, steps)?;
    state.changed(&app);
    state.db.song(&id)
}

/// Sections of a song, at positions calculated from its score.
#[tauri::command]
pub(crate) fn flash_sections(state: Desktop<'_>, id: String) -> Result<Vec<Position>> {
    let meta = state.db.song(&id)?.result_meta.unwrap_or_default();
    let score = Score::read(stored_score(&meta)?)?;
    Ok(score.positions(meta["duration"].as_f64().unwrap_or_default()))
}

/// Ways to continue the song that are still possible.
#[tauri::command]
pub(crate) fn flash_continuation(state: Desktop<'_>, id: String) -> Result<Continuation> {
    continuation(&state.db, &id)
}

/// The sections a score consists of, independent of the length of the recording.
#[tauri::command]
pub(crate) fn flash_score_parts(state: Desktop<'_>, id: String) -> Result<Vec<Part>> {
    let meta = state.db.song(&id)?.result_meta.unwrap_or_default();
    Ok(Score::read(stored_score(&meta)?)?.parts())
}

/// How long a score plays at its own tempo, for songs that end before their score does.
#[tauri::command]
pub(crate) fn flash_score_seconds(score: String) -> Result<f64> {
    let score = Score::read(&score)?;
    Ok(score.seconds(score.end()))
}

/// Chords and header of a song for a sheet to play from.
#[tauri::command]
pub(crate) fn flash_chord_sheet(state: Desktop<'_>, id: String) -> Result<Sheet> {
    if !state.db.settings()?.labs_chord_sheet {
        return Err(message("labs_disabled"));
    }
    let meta = state.db.song(&id)?.result_meta.unwrap_or_default();
    Ok(Score::read(sheet_score(&meta)?)?.sheet())
}

/// The vocal line of a song with its chords, for a sheet of music.
#[tauri::command]
pub(crate) fn flash_lead_sheet(state: Desktop<'_>, id: String) -> Result<LeadSheet> {
    if !state.db.settings()?.labs_lead_sheet {
        return Err(message("labs_disabled"));
    }
    let meta = state.db.song(&id)?.result_meta.unwrap_or_default();
    let sheet = Score::read(sheet_score(&meta)?)?.lead_sheet();
    sheet.ok_or_else(|| message("flash_lead_sheet_unavailable"))
}

/// The score of a song with its sections in another order. The song itself stays unchanged.
#[tauri::command]
pub(crate) fn flash_arrange_score(
    state: Desktop<'_>,
    id: String,
    order: Vec<usize>,
) -> Result<String> {
    let meta = state.db.song(&id)?.result_meta.unwrap_or_default();
    Ok(score::arrange(stored_score(&meta)?, &order)?)
}

fn stored_score(meta: &Value) -> Result<&str> {
    let score = meta["flash"]["score"].as_str();
    score.ok_or_else(|| message("flash_score_missing"))
}

/// The score to make a sheet from. YuE2 writes the same notation as Flash.
/// Songs joined from several parts only keep the score of the first one, which is no use here.
fn sheet_score(meta: &Value) -> Result<&str> {
    let joined = !meta["extended_duration_parts"].is_null();
    let yue2 = ["planned_score", "abc"].map(|key| meta[key].as_str());
    let yue2 = yue2.into_iter().flatten().next().filter(|_| !joined);
    yue2.map_or_else(|| stored_score(meta), Ok)
}

/// Queued songs of this engine still need its files.
fn ensure_unused(state: &AppState) -> Result<()> {
    let queued = state
        .db
        .pending_song_params()?
        .iter()
        .any(|params| params["model_selection"]["provider"] == PROVIDER);
    if queued {
        return Err(message("flash_in_use"));
    }
    Ok(())
}

async fn while_unused(
    state: &Desktop<'_>,
    work: impl FnOnce(&AppState) -> Result<()> + Send + 'static,
) -> Result<()> {
    let operation = state.runtime.try_begin(OperationKind::Models)?;
    let state = state.inner().clone();
    blocking(move || {
        let _operation = operation;
        ensure_unused(&state)?;
        state.flash.stop();
        work(&state)
    })
    .await
}

#[tauri::command]
pub(crate) fn flash_live(state: Desktop<'_>) -> Option<live::LiveStatus> {
    state.flash.live.status()
}

/// Raw audio for the preview, without exposing the service address to the page.
#[tauri::command]
pub(crate) async fn flash_pcm(
    state: Desktop<'_>,
    song_id: String,
    start: u64,
    frames: u64,
) -> Result<tauri::ipc::Response> {
    let bytes = state.flash.live.pcm(&song_id, start, frames).await?;
    Ok(tauri::ipc::Response::new(bytes))
}

#[tauri::command]
pub(crate) async fn flash_control(
    state: Desktop<'_>,
    song_id: String,
    action: live::Control,
) -> Result<()> {
    state.flash.live.control(&song_id, action).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sheets_use_the_score_of_flash_or_yue2_but_not_of_joined_songs() {
        let score = |meta: Value| sheet_score(&meta).map(str::to_owned).ok();
        let some = |text: &str| Some(text.to_owned());
        assert_eq!(score(json!({"flash": {"score": "flash"}})), some("flash"));
        assert_eq!(score(json!({"planned_score": "planned"})), some("planned"));
        assert_eq!(score(json!({"abc": "supplied"})), some("supplied"));
        let joined = json!({"abc": "first part", "extended_duration_parts": 2});
        assert_eq!(score(joined), None);
        assert_eq!(score(json!({})), None);
    }
}
