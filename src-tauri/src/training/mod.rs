//! Training of adapters: recordings of the user with their rights, descriptions and sections,
//! and the jobs that train with them. Everything stays in the data folder of the app.
mod checks;
pub mod comparison;
pub(crate) mod computer;
pub mod dataset;
pub mod desktop;
pub mod export;
pub(crate) mod files;
pub(crate) mod import;
pub mod jobs;
mod library;
mod measure;
mod options;
pub mod origin;
mod readiness;
mod sections;
mod store;
pub(crate) mod take_over;
#[cfg(test)]
mod tests;
pub mod trainer;

use crate::{db::Database, error::Result, leftovers, stems::valid_id};
use std::path::{Path, PathBuf};

/// Marks the folder of a recording that is still being copied.
const STAGING: &str = ".recording-";

fn recordings(root: &Path) -> PathBuf {
    root.join("training")
}

/// Clean up after an interrupted run: copies of recordings that no dataset knows, and trainings
/// with their comparisons.
pub(crate) fn recover(db: &Database) -> Result<()> {
    let known = db.training_recording_ids()?;
    leftovers::remove(&recordings(&db.root), |name| {
        name.starts_with(STAGING) || (valid_id(name) && !known.contains(name))
    });
    jobs::recover(db)?;
    comparison::recover(db)
}
