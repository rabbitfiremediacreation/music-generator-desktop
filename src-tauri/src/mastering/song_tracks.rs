//! Separated tracks of a song outside a master job, for proposals and previews. Nothing is
//! separated here, so these requests never wait for the GPU.
use super::{decision, ending::Ending, separation, work::Work, Options, Style, Treatment};
use crate::{
    audio_export::{self, AudioFormat},
    error::{message, Result},
    state::AppState,
};
use serde::Serialize;
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

/// Like `with_song`, but gives `None` without running `task` if the song has no complete tracks yet.
pub(crate) async fn with_tracks<T: Send + 'static>(
    state: &AppState,
    id: &str,
    cancel: CancellationToken,
    task: impl FnOnce(&Path, &Path, &Path, &Work) -> Result<T> + Send + 'static,
) -> Result<Option<T>> {
    with_song(state, id, true, cancel, |audio, tracks, folder, work| {
        tracks
            .map(|tracks| task(audio, tracks, folder, work))
            .transpose()
    })
    .await
}

/// Whether the song has complete tracks, so that a master of it needs no separation.
pub(crate) async fn exist(state: &AppState, id: &str, cancel: CancellationToken) -> Result<bool> {
    let found = with_tracks(state, id, cancel, |_, _, _, _| Ok(())).await?;
    Ok(found.is_some())
}

/// Run `task` with the original as WAV file, its separated tracks if requested and complete, a folder
/// for files in between and the work it may report to. `cancel` stops the conversion, the lookup
/// and the task.
pub(crate) async fn with_song<T: Send + 'static>(
    state: &AppState,
    id: &str,
    include_tracks: bool,
    cancel: CancellationToken,
    task: impl FnOnce(&Path, Option<&Path>, &Path, &Work) -> Result<T> + Send + 'static,
) -> Result<T> {
    let song = state.db.song(id)?;
    let source = PathBuf::from(
        song.audio_path()
            .filter(|_| song.status == "done")
            .ok_or_else(|| message("Song audio is unavailable"))?,
    );
    let audio = audio_export::convert(
        &state.resources,
        &state.db.root,
        id,
        &source,
        AudioFormat::Wav,
        &cancel,
    )
    .await?;
    let desk = separation::workspace(&state.db.media()?)?;
    let tracks = if include_tracks {
        let master = song.master.as_ref().map(|master| master.id.as_str());
        separation::existing(state, master, id, &source, &audio, desk.path(), &cancel).await?
    } else {
        None
    };
    tokio::task::spawn_blocking(move || {
        let work = Work::new(cancel);
        task(&audio, tracks.as_deref(), desk.path(), &work)
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

/// What the app would do with the separated tracks of a song.
#[derive(Debug, Serialize)]
pub(crate) struct Proposal {
    /// The chosen or detected style. Missing with an own curve.
    pub style: Option<Style>,
    /// Missing while the song has no separated tracks.
    pub treatment: Option<Treatment>,
    /// The fade-out in seconds that suits a song that breaks off. Missing for any other ending.
    pub fade_out: Option<f64>,
}

/// What the app proposes for the ending and each track of song `id` with the preset, style and curve of
/// `options`. Without a style or an own curve the app detects the style from the song. A strength
/// above 100 % is refused.
pub(crate) async fn proposals(
    state: &AppState,
    id: &str,
    options: Options,
    cancel: CancellationToken,
) -> Result<Proposal> {
    let options = state.db.master_options(id, options)?;
    with_song(state, id, true, cancel, move |audio, tracks, _, work| {
        Ok(Proposal {
            style: options.style,
            treatment: tracks
                .map(|tracks| decision::proposals(tracks, options, work))
                .transpose()?,
            fade_out: Ending::of(audio, work)?.proposal(),
        })
    })
    .await
}
