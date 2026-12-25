//! Separated tracks of a song outside a master job, for proposals and previews. Nothing is
//! separated here, so these requests never wait for the GPU.
use super::{decision, separation, work::Work, Options, Style, Treatment};
use crate::{
    audio_export::{self, AudioFormat},
    error::{message, Result},
    state::AppState,
};
use serde::Serialize;
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

/// Run `task` with the original as WAV file, its separated tracks, a folder for files in between
/// and the work it may report to. Gives `None` if the song has no complete tracks yet. `cancel`
/// stops the conversion, the lookup and the task.
pub(crate) async fn with_tracks<T: Send + 'static>(
    state: &AppState,
    id: &str,
    cancel: CancellationToken,
    task: impl FnOnce(&Path, &Path, &Path, &Work) -> Result<T> + Send + 'static,
) -> Result<Option<T>> {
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
    let master = song.master.as_ref().map(|master| master.id.as_str());
    let found =
        separation::existing(state, master, id, &source, &audio, desk.path(), &cancel).await?;
    let Some(tracks) = found else {
        return Ok(None);
    };
    tokio::task::spawn_blocking(move || {
        let work = Work::new(cancel);
        task(&audio, &tracks, desk.path(), &work).map(Some)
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
}

/// What the app proposes for each track of song `id` with the preset, style and curve of
/// `options`. Without a style or an own curve the app detects the style from the song. A strength
/// above 100 % is refused.
pub(crate) async fn proposals(
    state: &AppState,
    id: &str,
    options: Options,
    cancel: CancellationToken,
) -> Result<Proposal> {
    let options = state.db.resolve_curve(options)?;
    if !options.valid() {
        return Err(message("stem_parameters"));
    }
    let options = options.for_song(&state.db.song(id)?);
    let treatment = with_tracks(state, id, cancel, move |_, tracks, _, work| {
        decision::proposals(tracks, options, work)
    })
    .await?;
    Ok(Proposal {
        style: options.style,
        treatment,
    })
}
