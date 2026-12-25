//! Checkpoints of a training that are kept next to the installed adapters only until a listening
//! comparison has used them. They are never offered for songs.
use crate::{
    error::Result,
    leftovers,
    lora::{directory, read, Adapter, MODEL_FOLDER, STAGING_FOLDER},
};
use std::{collections::HashSet, path::Path};

impl Adapter {
    pub(crate) fn is_candidate(&self) -> bool {
        self.trained
            .as_ref()
            .is_some_and(|trained| trained.candidate)
    }
}

/// Take an adapter out of the models folder at once, and delete it then.
pub(in crate::lora) fn discard(models: &Path, id: &str) -> Result<()> {
    let target = directory(models, MODEL_FOLDER, id)?;
    let trash = tempfile::Builder::new()
        .prefix(".remove-")
        .tempdir_in(models.join(MODEL_FOLDER))?;
    Ok(std::fs::rename(target, trash.path().join("adapter"))?)
}

/// Delete all candidates except the `needed` ones. Tells whether there were any.
pub(crate) fn remove_candidates(models: &Path, needed: &HashSet<String>) -> bool {
    let entries = std::fs::read_dir(models.join(MODEL_FOLDER));
    let unused: Vec<_> = entries
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|id| !needed.contains(id))
        .filter(|id| read(models, id).is_ok_and(|adapter| adapter.is_candidate()))
        .collect();
    for id in &unused {
        if let Err(error) = discard(models, id) {
            tracing::warn!(%error, "Could not remove an adapter of a comparison");
        }
    }
    !unused.is_empty()
}

/// Clean up after an interrupted run, when nothing copies adapters yet.
pub(crate) fn recover(models: &Path, needed: &HashSet<String>) {
    leftovers::remove(&models.join(STAGING_FOLDER), |name| {
        name.starts_with(".tmp")
    });
    remove_candidates(models, needed);
}
