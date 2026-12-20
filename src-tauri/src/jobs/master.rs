//! Master a finished song. The original stays untouched, a failed run keeps the last master.
use crate::{
    audio_export::{self, tags, AudioFormat},
    db::safe_song_path,
    engine::progress::Progress,
    error::{message, Error, Result},
    mastering::{
        render::render,
        separation,
        store::{part, remove_file, Job},
        Way,
    },
    runtime::Operation,
    state::AppState,
};
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

#[cfg(test)]
mod tests;

/// Run one queued master. `changed` announces that it moved from separating to rendering.
/// A closing app keeps the job, so the restored queue continues it.
pub(super) async fn run(
    state: &AppState,
    id: &str,
    operation: &Operation,
    changed: impl Fn(),
    report: impl Fn(Progress, u8),
) {
    let result = master(state, id, &operation.cancellation(), changed, &report).await;
    if result.is_err() && state.runtime.is_shutdown() {
        return;
    }
    match result {
        Ok(()) => report(Progress::new("complete"), 100),
        Err(error) => {
            let _ = state.db.fail_master(id, &error);
        }
    }
}

async fn master(
    state: &AppState,
    id: &str,
    cancel: &CancellationToken,
    changed: impl Fn(),
    report: &impl Fn(Progress, u8),
) -> Result<()> {
    let job = state.db.master_job(id)?;
    let work = separation::workspace(&state.db.root)?;
    let audio = local_wav(state, &job, work.path(), cancel).await?;
    let (tracks, way) = if job.options.tracks {
        report(Progress::new("separating"), 2);
        match separation::tracks(state, id, &job, &audio, work.path(), cancel).await {
            Ok(tracks) => (Some(tracks), Way::Tracks),
            Err(Error::Cancelled) => return Err(Error::Cancelled),
            Err(error) => {
                tracing::warn!(%error, "Mastering continues without separated tracks");
                (None, Way::Fallback)
            }
        }
    } else {
        (None, Way::Stereo)
    };
    state.db.render_master(id)?;
    changed();
    report(Progress::new("mastering"), 60);
    let target = work.path().join("master.wav");
    let (folder, output, options) = (work.path().to_owned(), target.clone(), job.options);
    let stopped = cancel.clone();
    let measured = tokio::task::spawn_blocking(move || {
        render(
            &audio,
            tracks.as_deref(),
            &folder,
            &output,
            options,
            &stopped,
        )
    })
    .await
    .map_err(|error| message(error.to_string()))??;
    report(Progress::new("saving"), 96);
    let songs = PathBuf::from(state.db.settings()?.songs_dir);
    publish(&job, &target, &songs).await?;
    let outcome = measured.outcome(options, way);
    match state.db.finish_master(id, &job.file, &outcome) {
        Ok(replaced) => {
            if let Some(replaced) = replaced {
                remove_file(&safe_song_path(&songs, &replaced)?)?;
            }
            Ok(())
        }
        Err(error) => {
            remove_file(&safe_song_path(&songs, &job.file)?)?;
            Err(error)
        }
    }
}

/// Copy the original next to the other working files, where the separation may read it too.
async fn local_wav(
    state: &AppState,
    job: &Job,
    work: &Path,
    cancel: &CancellationToken,
) -> Result<PathBuf> {
    let wav = audio_export::convert(
        &state.resources,
        &state.db.root,
        &job.song.id,
        &job.source,
        AudioFormat::Wav,
        cancel,
    )
    .await?;
    let local = work.join("original.wav");
    crate::download::ensure_space(work, wav.metadata()?.len() * WORK_COPIES)?;
    tokio::fs::copy(wav, &local).await?;
    Ok(local)
}

/// The float files in between and the result are up to this many times as large as the original.
const WORK_COPIES: u64 = 8;

/// Move the master into the song folder under the name the job has reserved for it.
async fn publish(job: &Job, master: &Path, songs: &Path) -> Result<()> {
    let meta = job.song.result_meta.as_ref();
    if let Some(provenance) = meta.and_then(crate::audio_provenance::comment) {
        let tagged = master.to_owned();
        tokio::task::spawn_blocking(move || tags::write(&tagged, "wav", &provenance))
            .await
            .map_err(|error| message(error.to_string()))??;
    }
    let target = safe_song_path(songs, &job.file)?;
    let growing = safe_song_path(songs, &part(&job.file))?;
    let moved = async {
        tokio::fs::copy(master, &growing).await?;
        tokio::fs::rename(&growing, target).await
    }
    .await;
    if let Err(error) = moved {
        remove_file(&growing)?;
        return Err(error.into());
    }
    Ok(())
}
