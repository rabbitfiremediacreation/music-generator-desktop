//! Separated tracks between two attempts at the same master. The raw tracks of the song that was
//! separated last stay on disk, about 85 MB per minute. They go when the tracks of another song are
//! needed, when the master is removed or when the song is deleted.
use super::{audio::Source, store::Job};
use crate::{
    db::Database,
    error::Result,
    state::AppState,
    stems::{jobs::tracks, managed_dir},
};
use std::path::{Path, PathBuf};
use tempfile::TempDir;
use tokio_util::sync::CancellationToken;

/// A folder for the files of one run. Leftovers of a crash are removed at the next start.
pub(crate) fn workspace(root: &Path) -> Result<TempDir> {
    let masters = folder(root);
    std::fs::create_dir_all(&masters)?;
    Ok(tempfile::Builder::new()
        .prefix(".master-")
        .tempdir_in(masters)?)
}

fn folder(root: &Path) -> PathBuf {
    root.join("stems").join("masters")
}

/// Find the tracks of an earlier attempt or of a stem project, or separate `audio` in `work`.
/// Damaged or incomplete tracks are made again.
pub(crate) async fn tracks(
    state: &AppState,
    id: &str,
    job: &Job,
    audio: &Path,
    work: &Path,
    cancel: &CancellationToken,
) -> Result<PathBuf> {
    let Source { rate, frames, .. } = Source::open(audio)?;
    let shape = (rate, frames);
    let kept = managed_dir(&state.db.root, "masters", id)?;
    if kept.is_dir() && tracks::usable(&kept, shape, cancel).await? {
        return Ok(kept);
    }
    discard(&state.db.root, |_| false)?;
    let project =
        tracks::from_project(state, &job.song.id, &job.source, shape, work, cancel).await?;
    let fresh = match project {
        Some(tracks) => tracks,
        None => {
            let tracks = work.join("tracks");
            std::fs::create_dir(&tracks)?;
            tracks::separate(state, audio, shape, &tracks, cancel).await?;
            tracks
        }
    };
    std::fs::rename(&fresh, &kept)?;
    Ok(kept)
}

/// Remove the tracks of masters that no longer exist.
pub(crate) fn discard_unused(db: &Database) -> Result<()> {
    let masters = db.master_ids()?;
    discard(&db.root, |id| masters.contains(id))
}

fn discard(root: &Path, keep: impl Fn(&str) -> bool) -> Result<()> {
    let entries = match std::fs::read_dir(folder(root)) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if !name.starts_with('.') && !keep(&name) {
            std::fs::remove_dir_all(entry.path())?;
        }
    }
    Ok(())
}
