//! Datasets for training adapters: recordings of the user with their rights, descriptions and
//! sections. Everything stays in the data folder of the app.
pub mod dataset;
pub mod desktop;
pub mod export;
pub(crate) mod files;
pub(crate) mod import;
mod library;
mod measure;
pub mod origin;
mod readiness;
mod sections;
mod store;
#[cfg(test)]
mod tests;

use crate::{db::Database, error::Result, leftovers, stems::valid_id};
use std::path::{Path, PathBuf};

/// Marks the folder of a recording that is still being copied.
const STAGING: &str = ".recording-";

fn recordings(root: &Path) -> PathBuf {
    root.join("training")
}

/// Remove the copies of recordings that no dataset knows, left behind by an interrupted run.
pub(crate) fn recover(db: &Database) -> Result<()> {
    let known = db.training_recording_ids()?;
    leftovers::remove(&recordings(&db.root), |name| {
        name.starts_with(STAGING) || (valid_id(name) && !known.contains(name))
    });
    Ok(())
}
