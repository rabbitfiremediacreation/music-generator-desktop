//! Move the app-managed model files into another models folder.
//!
//! Switching the folder without moving files is a plain settings change.

use crate::{
    configuration::validate_settings,
    error::{message, Error, Result},
    folder_move::{relocation, same_folder, Plan, Preview},
    import::ImportProgress,
    runtime::OperationKind,
    state::AppState,
    types::Settings,
    verification::ModelVerifier,
};
use serde::Deserialize;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

mod inventory;

#[derive(Deserialize)]
pub struct Request {
    pub models_dir: String,
}

pub(crate) fn plan(old: &Path, target: &Path) -> Result<Plan> {
    Plan::new(inventory::managed_files(old), old, target)
}

/// Describe what moving the managed model files from `old` to `target` involves.
pub fn preview(old: &Path, target: &Path) -> Result<Preview> {
    Ok(plan(old, target)?.preview(old, target))
}

/// Move the managed model files into another folder and point the app at it.
///
/// Settings are saved only after every file arrived; a failed or cancelled move restores
/// the old folder. Like any folder change it waits for queued songs and model downloads.
pub async fn change(
    state: Arc<AppState>,
    request: Request,
    authorize: impl FnOnce(&Path) -> Result<()>,
    progress: impl Fn(ImportProgress) + Send + 'static,
) -> Result<Settings> {
    let operation = state.runtime.try_begin(OperationKind::ModelFolder)?;
    let before = state.db.settings()?;
    let old = PathBuf::from(&before.models_dir);
    let target = PathBuf::from(request.models_dir.trim());
    if !target.is_absolute() {
        return Err(message("Select an absolute data folder"));
    }
    if same_folder(&old, &target) {
        return Err(message("models_folder_unchanged"));
    }
    if state.db.busy()? {
        return Err(message(
            "Finish or cancel queued songs before changing folders",
        ));
    }
    std::fs::create_dir_all(&target).map_err(|_| message("path_access"))?;
    authorize(&target)?;
    state.stop_engine();
    let cancel = operation.cancellation();
    tokio::task::spawn_blocking(move || {
        let _operation = operation;
        let plan = plan(&old, &target)?;
        if !plan.preview(&old, &target).can_move {
            return Err(message("models_folder_space"));
        }
        let relocation = relocation::Relocation::run(&old, &target, &plan, &cancel, &progress)?;
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let mut settings = before.clone();
        settings.models_dir = target.to_string_lossy().into();
        validate_settings(&settings)?;
        state.db.save_settings(&settings)?;
        let proofs = relocation.commit();
        if let Err(error) = ModelVerifier::open(&state.db.root).relocate(&proofs) {
            tracing::warn!(%error, "Moved models will be verified again");
        }
        state.apply_engine_settings(&before, &settings);
        Ok(settings)
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

#[cfg(test)]
mod tests;
