//! What the mixer asks for. Nothing here has a tool for agents or a route for phones.
use super::{apply, clean, list, passage, Origin, TrackEffect};
use crate::{
    error::Result,
    mastering::effect::{ensure_usable, render, run, show, Effect},
    state::AppState,
    work_folder,
};
use std::sync::Arc;
use tauri::ipc::Channel;
use vst3_host_client::{Change, State};

type Desktop<'a> = tauri::State<'a, Arc<AppState>>;

/// The finished effects of a project. Starts nothing, also while Labs is off.
#[tauri::command]
pub(crate) fn stem_track_effects(state: Desktop<'_>, id: String) -> Result<Vec<TrackEffect>> {
    list(&state, &id)
}

/// Open the window of an effect next to a passage of the track `source`, and answer with the last
/// settings once it is closed. `changes` receives them earlier, and keeps them if the effect fails.
#[tauri::command]
pub(crate) async fn stem_open_effect(
    state: Desktop<'_>,
    id: String,
    source: String,
    effect: Effect,
    request: u64,
    changes: Channel<Change>,
) -> Result<Option<State>> {
    ensure_usable(&state.db, &effect)?;
    let worker = state.inner().clone();
    run(&state, request, move |close| {
        let folder = work_folder::create(&worker.db.root)?;
        let excerpt = folder.path().join("excerpt.wav");
        let timing = passage(&worker, &id, &source, &excerpt, close)?;
        show(&effect, &excerpt, timing, close, |change| {
            let _ = changes.send(change);
        })
    })
    .await
}

/// Send the whole track `source` through an effect. `progress` hears the finished percent.
#[tauri::command]
pub(crate) async fn stem_apply_effect(
    state: Desktop<'_>,
    id: String,
    source: String,
    effect: Effect,
    request: u64,
    progress: Channel<u8>,
) -> Result<TrackEffect> {
    ensure_usable(&state.db, &effect)?;
    let worker = state.inner().clone();
    run(&state, request, move |stop| {
        let origin = Origin { source, effect };
        apply(
            &worker,
            &id,
            origin,
            stop,
            |effect, input, output, timing| {
                render(effect, input, output, timing, stop, |done| {
                    let _ = progress.send((done * 100.0) as u8);
                })
            },
        )
    })
    .await
}

/// Delete what only the undo history of the mixer needed, which has just been closed.
#[tauri::command]
pub(crate) async fn stem_clean_effects(state: Desktop<'_>, id: String) -> Result<()> {
    clean(&state, &id)
}
