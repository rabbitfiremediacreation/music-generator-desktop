//! Private folders for one job, directly in the data folder. They can hold lyrics and audio.
//!
//! A lock file in the data folder tells whether somebody may still use such a folder. Every app
//! and every engine supervisor holds a shared lock until it ends, however it ends. Only a starting
//! app that briefly gets the lock for itself removes what an interrupted run left behind.
use crate::leftovers::{self, best_effort};
use fs2::FileExt;
use std::{
    ffi::OsString,
    fs::{File, OpenOptions},
    io,
    path::{Path, PathBuf},
};
use tempfile::TempDir;

pub(crate) const PREFIX: &str = "music-job-";
const RANDOM_CHARACTERS: usize = 6;
const LOCK: &str = "work-folders.lock";
const LOCK_VARIABLE: &str = "MUSIC_GENERATOR_WORK_FOLDERS_LOCK";

/// Keeps the work folders of this app safe from other apps with the same data folder.
pub(crate) struct Claim {
    _lock: File,
}

/// Create a folder that disappears with its owner, or at the next start after a crash.
pub(crate) fn create(data: &Path) -> io::Result<TempDir> {
    tempfile::Builder::new()
        .prefix(PREFIX)
        .rand_bytes(RANDOM_CHARACTERS)
        .tempdir_in(data)
}

/// Remove abandoned folders unless another app or engine is running, and claim the data folder.
/// Call this before the first job. The claim must live as long as the app. Without a lock nothing
/// is removed, and the app starts all the same.
pub(crate) fn claim(data: &Path) -> Option<Claim> {
    let path = data.join(LOCK);
    let lock = best_effort(
        &path,
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path),
    )?;
    if FileExt::try_lock_exclusive(&lock).is_ok() {
        if let Some(data) = best_effort(data, data.canonicalize()) {
            leftovers::remove(&data, is_work_folder);
        }
        best_effort(&path, FileExt::unlock(&lock))?;
    }
    best_effort(&path, FileExt::lock_shared(&lock))?;
    Some(Claim { _lock: lock })
}

/// Tell an engine supervisor below `data` which lock to hold.
pub(crate) fn lock_variable(data: &Path) -> (&'static str, PathBuf) {
    (LOCK_VARIABLE, data.join(LOCK))
}

/// Hold the lock named by the app that started this supervisor.
pub(crate) fn hold_for_engine() -> Option<File> {
    hold(std::env::var_os(LOCK_VARIABLE)?)
}

fn hold(path: OsString) -> Option<File> {
    let lock = File::open(path).ok()?;
    FileExt::try_lock_shared(&lock).ok()?;
    Some(lock)
}

fn is_work_folder(name: &str) -> bool {
    name.strip_prefix(PREFIX).is_some_and(|random| {
        random.len() == RANDOM_CHARACTERS && random.bytes().all(|byte| byte.is_ascii_alphanumeric())
    })
}

#[cfg(test)]
mod tests;
