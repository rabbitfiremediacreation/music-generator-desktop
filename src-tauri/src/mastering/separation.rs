//! Separated tracks between two attempts at the same master. The raw tracks of the song that was
//! separated last stay on disk, about 85 MB per minute. They go when the tracks of another song are
//! needed, when the master is removed or when the song is deleted.
use super::{audio::Source, store::Job};
use crate::{
    db::Database,
    error::Result,
    media_folder::MediaFolder,
    state::AppState,
    stems::{jobs::tracks, managed_dir},
};
use std::path::{Path, PathBuf};
use tempfile::TempDir;
use tokio_util::sync::CancellationToken;

/// A folder for the files of one run. Leftovers of a crash are removed at the next start.
pub(crate) fn workspace(media: &MediaFolder) -> Result<TempDir> {
    let masters = folder(media);
    media.create(&masters)?;
    Ok(tempfile::Builder::new()
        .prefix(".master-")
        .tempdir_in(masters)?)
}

fn folder(media: &MediaFolder) -> PathBuf {
    media.stems().join("masters")
}

/// Find the tracks of an earlier attempt or of a stem project, or separate `audio` in `work`.
/// Damaged or incomplete tracks are made again. If that is impossible, the tracks kept for another
/// song stay.
pub(crate) async fn tracks(
    state: &AppState,
    id: &str,
    job: &Job,
    audio: &Path,
    work: &Path,
    cancel: &CancellationToken,
) -> Result<PathBuf> {
    let media = state.db.media()?;
    let kept = managed_dir(&media, "masters", id)?;
    let found = existing(
        state,
        Some(id),
        &job.song.id,
        &job.source,
        audio,
        work,
        cancel,
    )
    .await?;
    if found.as_ref() == Some(&kept) {
        return Ok(kept);
    }
    if found.is_none() {
        tracks::ensure_available(state)?;
    }
    discard(&media, |_| false)?;
    let fresh = match found {
        Some(tracks) => tracks,
        None => {
            let tracks = work.join("tracks");
            std::fs::create_dir(&tracks)?;
            tracks::separate(state, audio, shape(audio)?, &tracks, cancel).await?;
            tracks
        }
    };
    std::fs::rename(&fresh, &kept)?;
    Ok(kept)
}

/// Complete tracks of `audio` that need no separation: those kept for the master `id`, or those of
/// a stem project of the same `source` file, linked into `work`.
pub(crate) async fn existing(
    state: &AppState,
    id: Option<&str>,
    song: &str,
    source: &Path,
    audio: &Path,
    work: &Path,
    cancel: &CancellationToken,
) -> Result<Option<PathBuf>> {
    let shape = shape(audio)?;
    if let Some(id) = id {
        let kept = managed_dir(&state.db.media()?, "masters", id)?;
        if kept.is_dir() && tracks::usable(&kept, shape, cancel).await? {
            return Ok(Some(kept));
        }
    }
    tracks::from_project(state, song, source, shape, work, cancel).await
}

/// Rate and length of a recording.
fn shape(audio: &Path) -> Result<(u32, u64)> {
    let Source { rate, frames, .. } = Source::open(audio)?;
    Ok((rate, frames))
}

/// Remove the tracks of masters that no longer exist.
pub(crate) fn discard_unused(db: &Database) -> Result<()> {
    let masters = db.master_ids()?;
    discard(&db.media()?, |id| masters.contains(id))
}

fn discard(media: &MediaFolder, keep: impl Fn(&str) -> bool) -> Result<()> {
    let entries = match std::fs::read_dir(folder(media)) {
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
