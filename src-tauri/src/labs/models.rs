//! State and download of the model files of a Labs engine.
use super::LabsEngine;
use crate::{
    catalog::{self, Selection},
    download::DownloadProgress,
    error::Result,
    state::AppState,
    verification::ModelVerifier,
};
use serde::Serialize;
use std::path::Path;
use tokio_util::sync::CancellationToken;

/// What a Labs dialog shows. It contains no paths.
#[derive(Debug, Serialize)]
pub(crate) struct Status {
    /// Goes into the request of a song and into the cancellation of a download.
    selection: Selection,
    engine_revision: String,
    /// Why this computer cannot use the feature yet, such as a missing engine or license decision.
    unavailable_reason: Option<String>,
    models_ready: bool,
    total_bytes: u64,
    missing_bytes: u64,
    free_bytes: Option<u64>,
    max_seconds: u32,
}

/// `None` hides the feature in builds and on computers that do not offer it.
pub(super) fn status(state: &AppState, selection: Selection) -> Result<Option<Status>> {
    let catalog = catalog::catalog();
    let profile = catalog
        .profile(&selection)
        .filter(|_| LabsEngine::of(&selection).is_some_and(LabsEngine::offered));
    let Some(profile) = profile else {
        return Ok(None);
    };
    let folder = state.db.settings()?.models_dir;
    let folder = Path::new(&folder);
    let models = catalog.required(&selection)?;
    let runtime_state = catalog::ensure_runtime(&selection, &state.resources, &state.db.root);
    Ok(Some(Status {
        engine_revision: profile.runtime.revision.clone(),
        unavailable_reason: runtime_state.err().map(|error| error.to_string()),
        models_ready: catalog::cached(&selection, folder, &ModelVerifier::open(&state.db.root))?,
        total_bytes: models.iter().map(|model| model.estimated_bytes).sum(),
        missing_bytes: catalog::missing_bytes(folder, &models),
        free_bytes: fs2::available_space(folder).ok(),
        max_seconds: profile.capabilities.max_duration,
        selection,
    }))
}

/// Refuse a download before anything starts if switch, license or engine are missing.
pub(super) fn ensure_downloadable(state: &AppState, selection: &Selection) -> Result<()> {
    super::ensure_enabled(&state.db.settings()?, selection)?;
    catalog::ensure_runtime(selection, &state.resources, &state.db.root)
}

/// Get the weights. The active model stays as it is.
/// Settings are read here, because the switch can go off while the engine checks the graphics card.
pub(super) async fn fetch(
    state: &AppState,
    selection: &Selection,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress) + Sync,
) -> Result<()> {
    catalog::prepare_profile(
        &catalog::catalog(),
        &state.db,
        &state.db.settings()?,
        selection,
        cancel,
        progress,
    )
    .await
}
