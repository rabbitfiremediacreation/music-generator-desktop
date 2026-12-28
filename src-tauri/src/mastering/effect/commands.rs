//! What the mastering dialog asks for, and the search the mixer shares with it. Nothing here has a
//! tool for agents or a route for phones.
use super::{
    ensure_usable,
    found::Effects,
    host::{ensure_enabled, error},
    window, Effect,
};
use crate::{
    error::{message, Error, Result},
    mastering::Options,
    state::AppState,
};
use std::{path::PathBuf, sync::Arc, time::Duration};
use tauri::ipc::Channel;
use tokio_util::sync::CancellationToken;
use vst3_host_client::{Change, Check, Failure, Found, Scan, State};

type Desktop<'a> = tauri::State<'a, Arc<AppState>>;

/// A plug-in that loads longer is reported as hung and can be checked again on its own.
const LIMIT: Duration = Duration::from_secs(30);

/// The effects of the last search. Starts nothing.
#[tauri::command]
pub(crate) fn master_effects(state: Desktop<'_>) -> Result<Effects> {
    ensure_enabled(&state.db.settings()?)?;
    Ok(Effects::load(&state.db.root))
}

/// Search the usual folders. A cancelled search keeps the last result.
#[tauri::command]
pub(crate) async fn search_master_effects(state: Desktop<'_>, request: u64) -> Result<Effects> {
    let job = Scan {
        folders: &[],
        limit: LIMIT,
    };
    let found = look(&state, request, move |stop| {
        vst3_host_client::scan(&job, || stop.is_cancelled())
    })
    .await?;
    Effects::replace(&state.db.root, found)
}

/// Look again at one bundle the search had to give up, for as long as its dialogs need.
#[tauri::command]
pub(crate) async fn check_master_effect(
    state: Desktop<'_>,
    bundle: PathBuf,
    request: u64,
) -> Result<Effects> {
    if !Effects::load(&state.db.root).has_broken(&bundle) {
        return Err(message("effect_missing"));
    }
    let path = bundle.clone();
    let found = look(&state, request, move |stop| {
        let job = Check {
            bundle: &path,
            hidden: false,
        };
        vst3_host_client::check(&job, || stop.is_cancelled())
    })
    .await?;
    Effects::update(&state.db.root, &bundle, found)
}

/// Open the window of an effect and answer with the last settings once it is closed. `changes`
/// receives them earlier, and keeps them if the effect fails.
#[tauri::command]
pub(crate) async fn open_master_effect(
    state: Desktop<'_>,
    id: String,
    options: Options,
    effect: Effect,
    request: u64,
    changes: Channel<Change>,
) -> Result<Option<State>> {
    ensure_usable(&state.db, &effect)?;
    let close = begin(&state, request)?;
    let result = window::open(&state, &id, options, effect, close, move |change| {
        let _ = changes.send(change);
    })
    .await;
    state.master_effect.lock().unwrap().finish(request);
    result
}

/// Close the window or stop the search of `request`, also before it begins.
#[tauri::command]
pub(crate) fn stop_master_effect(state: Desktop<'_>, request: u64) {
    state.master_effect.lock().unwrap().cancel(request);
}

/// The effect of the last run for the active quality of a song, with its settings. Songs only
/// carry its name, as the settings can be large.
#[tauri::command]
pub(crate) fn chosen_master_effect(state: Desktop<'_>, id: String) -> Result<Option<Effect>> {
    state.db.master_effect(&id)
}

async fn look(
    state: &AppState,
    request: u64,
    search: impl FnOnce(&CancellationToken) -> std::result::Result<Found, Failure> + Send + 'static,
) -> Result<Found> {
    ensure_enabled(&state.db.settings()?)?;
    run(state, request, move |stop| search(stop).map_err(error)).await
}

/// Run `job` with foreign code as the only one, away from the threads that answer the interface.
pub(crate) async fn run<T: Send + 'static>(
    state: &AppState,
    request: u64,
    job: impl FnOnce(&CancellationToken) -> Result<T> + Send + 'static,
) -> Result<T> {
    let stop = begin(state, request)?;
    let result = tokio::task::spawn_blocking(move || job(&stop)).await;
    state.master_effect.lock().unwrap().finish(request);
    result.map_err(|error| message(error.to_string()))?
}

/// Make `request` the running one. It ends the one before.
fn begin(state: &AppState, request: u64) -> Result<CancellationToken> {
    let cancel = state.runtime.cancellation();
    let mut requests = state.master_effect.lock().unwrap();
    if !requests.begin(request, cancel.clone()) {
        return Err(Error::Cancelled);
    }
    Ok(cancel)
}
