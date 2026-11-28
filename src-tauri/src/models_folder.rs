//! Change the models folder after setup, optionally taking the managed model files along.

use crate::{
    configuration::validate_settings,
    error::{message, Error, Result},
    import::ImportProgress,
    runtime::OperationKind,
    state::AppState,
    types::Settings,
    verification::ModelVerifier,
};
use serde::{Deserialize, Serialize};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

mod inventory;
mod relocation;

#[derive(Deserialize)]
pub struct Request {
    pub models_dir: String,
    /// Move the managed model files; otherwise only the folder setting changes.
    pub move_models: bool,
}

#[derive(Serialize, Debug)]
pub struct Preview {
    /// Managed files the move would transfer.
    pub files: usize,
    pub bytes: u64,
    /// Managed files the target already holds; those originals stay in the old folder.
    pub existing: usize,
    /// The target is on another volume, so the move copies instead of renaming.
    pub copy_required: bool,
    pub free_bytes: Option<u64>,
    pub can_move: bool,
}

pub(crate) struct Plan {
    moves: Vec<PathBuf>,
    existing: usize,
    bytes: u64,
}

pub(crate) fn plan(old: &Path, target: &Path) -> Result<Plan> {
    let (existing, moves): (Vec<_>, Vec<_>) = inventory::managed_files(old)
        .into_iter()
        .partition(|file| target.join(file).symlink_metadata().is_ok());
    let bytes = moves
        .iter()
        .map(|file| old.join(file).metadata().map(|metadata| metadata.len()))
        .sum::<std::io::Result<u64>>()?;
    Ok(Plan {
        moves,
        existing: existing.len(),
        bytes,
    })
}

/// Describe what moving the managed model files from `old` to `target` involves.
pub fn preview(old: &Path, target: &Path) -> Result<Preview> {
    let plan = plan(old, target)?;
    let anchor = existing_ancestor(target);
    let copy_required = !same_volume(old, &anchor);
    let free_bytes = fs2::available_space(&anchor).ok();
    Ok(Preview {
        files: plan.moves.len(),
        bytes: plan.bytes,
        existing: plan.existing,
        copy_required,
        free_bytes,
        can_move: !copy_required || free_bytes.is_some_and(|free| free >= plan.bytes),
    })
}

/// Point the app at another models folder while no other operation runs.
///
/// With `move_models`, managed files move first; settings are saved only after every file
/// arrived, and a failed or cancelled move restores the old folder.
pub async fn change(
    state: Arc<AppState>,
    request: Request,
    authorize: impl FnOnce(&Path) -> Result<()>,
    progress: impl Fn(ImportProgress) + Send + 'static,
) -> Result<Settings> {
    let operation = state.runtime.try_begin(OperationKind::Models)?;
    let before = state.db.settings()?;
    let old = PathBuf::from(&before.models_dir);
    let target = PathBuf::from(request.models_dir.trim());
    if !target.is_absolute() {
        return Err(message("Select an absolute data folder"));
    }
    if same_folder(&old, &target) {
        return Err(message("models_folder_unchanged"));
    }
    std::fs::create_dir_all(&target).map_err(|_| message("path_access"))?;
    authorize(&target)?;
    state.stop_engine();
    let cancel = operation.cancellation();
    tokio::task::spawn_blocking(move || {
        let _operation = operation;
        let relocation = if request.move_models {
            let plan = plan(&old, &target)?;
            if !preview(&old, &target)?.can_move {
                return Err(message("models_folder_space"));
            }
            Some(relocation::Relocation::run(
                &old, &target, &plan, &cancel, &progress,
            )?)
        } else {
            None
        };
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let mut settings = before.clone();
        settings.models_dir = target.to_string_lossy().into();
        validate_settings(&settings)?;
        state.db.save_settings(&settings)?;
        if let Some(relocation) = relocation {
            let proofs = relocation.commit();
            if let Err(error) = ModelVerifier::open(&state.db.root).relocate(&proofs) {
                tracing::warn!(%error, "Moved models will be verified again");
            }
        }
        state.apply_engine_settings(&before, &settings);
        Ok(settings)
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

fn same_folder(old: &Path, target: &Path) -> bool {
    old == target
        || matches!((old.canonicalize(), target.canonicalize()), (Ok(old), Ok(target)) if old == target)
}

/// The closest existing folder, which decides the volume of a target not created yet.
fn existing_ancestor(path: &Path) -> PathBuf {
    path.ancestors()
        .find(|ancestor| ancestor.is_dir())
        .unwrap_or(path)
        .to_owned()
}

#[cfg(unix)]
fn same_volume(old: &Path, target: &Path) -> bool {
    use std::os::unix::fs::MetadataExt;
    matches!((old.metadata(), target.metadata()), (Ok(old), Ok(target)) if old.dev() == target.dev())
}

#[cfg(not(unix))]
fn same_volume(old: &Path, target: &Path) -> bool {
    old.components().next() == target.components().next()
}

#[cfg(test)]
mod tests;
