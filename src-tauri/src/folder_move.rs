//! Move files the app manages into another folder, with progress and a way back.

use crate::error::Result;
use serde::Serialize;
use std::path::{Path, PathBuf};

pub(crate) mod relocation;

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

impl Plan {
    /// Plan moving `files`, which are relative to `old`, without replacing any file in `target`.
    pub(crate) fn new(files: Vec<PathBuf>, old: &Path, target: &Path) -> Result<Self> {
        let (existing, moves): (Vec<_>, Vec<_>) = files
            .into_iter()
            .partition(|file| target.join(file).symlink_metadata().is_ok());
        let bytes = moves
            .iter()
            .map(|file| old.join(file).metadata().map(|metadata| metadata.len()))
            .sum::<std::io::Result<u64>>()?;
        Ok(Self {
            moves,
            existing: existing.len(),
            bytes,
        })
    }

    pub(crate) fn preview(&self, old: &Path, target: &Path) -> Preview {
        let anchor = existing_ancestor(target);
        let copy_required = !same_volume(old, &anchor);
        let free_bytes = fs2::available_space(&anchor).ok();
        Preview {
            files: self.moves.len(),
            bytes: self.bytes,
            existing: self.existing,
            copy_required,
            free_bytes,
            can_move: !copy_required || free_bytes.is_some_and(|free| free >= self.bytes),
        }
    }
}

pub(crate) fn same_folder(old: &Path, target: &Path) -> bool {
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
