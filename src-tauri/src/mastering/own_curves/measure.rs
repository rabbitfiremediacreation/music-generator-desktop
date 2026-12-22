//! Computes an own curve from songs, with the measurement that also decides about a master.
use super::{store::Entry, usable, Curve, BODY};
use crate::{
    analysis_format::engine_input,
    audio_export::{self, AudioFormat},
    audio_import::read_selection_with_limit,
    error::{message, Error, Result},
    mastering::{audio::Source, render, separation, work::Work},
    state::AppState,
};
use serde::Serialize;
use std::{
    ops::RangeInclusive,
    path::{Path, PathBuf},
};
use tokio_util::sync::CancellationToken;

/// How many songs one curve may come from.
pub(crate) const SONGS: RangeInclusive<usize> = 1..=20;
const MAX_FILE_BYTES: usize = 250 * 1024 * 1024;
const MAX_SECONDS: u64 = 30 * 60;
/// A band this far below the body holds no music, only what a codec or a low sample rate left.
const FLOOR_DB: f64 = -60.0;
/// A band less than this far above the noise of a 16-bit file counts as empty. That noise has a
/// fixed level, so it looks like loud highs once a quiet song is related to its body. Noise that was
/// added twice reaches 3 dB, the highs of songs at a normal level over 40 dB (`real_codecs`).
const CLEARANCE_DB: f64 = 10.0;
/// A song that reaches this many hertz counts as complete, although the highest band ends at 18 kHz.
/// That keeps MP3 files from 160 kbit/s usable, while those with 128 kbit/s end below.
const FULL_RANGE: f64 = 17_000.0;

/// A song that a curve is computed from.
pub(crate) enum Reference {
    /// The ID of a song in the library.
    Song(String),
    /// A file that the person chose in the dialog of the system.
    File(PathBuf),
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq)]
pub(crate) struct Progress {
    pub done: usize,
    pub total: usize,
}

/// Measure `references` one after another and store the mean of their curves as `name`.
pub(crate) async fn create(
    state: &AppState,
    name: &str,
    references: &[Reference],
    cancel: &CancellationToken,
    report: impl Fn(Progress),
) -> Result<Entry> {
    if !SONGS.contains(&references.len()) {
        return Err(message("master_curve_songs"));
    }
    state.db.check_curve_name(name)?;
    let total = references.len();
    let mut curves = Vec::with_capacity(total);
    for (done, reference) in references.iter().enumerate() {
        report(Progress { done, total });
        curves.push(measured(state, reference, cancel).await?);
    }
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    let mean = Curve::mean(&curves);
    if !usable(&mean) {
        return Err(message("master_curve_disjoint"));
    }
    state.db.add_master_curve(name, &mean)
}

/// The curve of one song. Every converted file lies in the working folder and disappears with it.
async fn measured(
    state: &AppState,
    reference: &Reference,
    cancel: &CancellationToken,
) -> Result<Curve> {
    let desk = separation::workspace(&state.db.root)?;
    let source = match reference {
        Reference::Song(id) => {
            let song = state.db.song(id)?;
            let path = song
                .audio_path()
                .filter(|_| song.status == "done")
                .ok_or_else(|| message("Song audio is unavailable"))?;
            PathBuf::from(path)
        }
        Reference::File(path) => copy(path, desk.path()).await?,
    };
    let wav = audio_export::convert(
        &state.resources,
        desk.path(),
        "reference",
        &source,
        AudioFormat::Wav,
        cancel,
    )
    .await
    .map_err(|error| match error {
        // The text of this code is about downloads.
        Error::Message(code) if code == "audio_conversion_failed" => message("audio_read"),
        error => error,
    })?;
    let work = Work::new(cancel.clone());
    blocking(move || curve(&wav, &work)).await
}

/// Copy a chosen file into `folder` as WAV or MP3, which the converter of the app reads.
async fn copy(path: &Path, folder: &Path) -> Result<PathBuf> {
    let (path, folder) = (path.to_owned(), folder.to_owned());
    blocking(move || {
        let audio =
            read_selection_with_limit(&path, MAX_FILE_BYTES).map_err(|error| match error {
                Error::Message(code) if code == "audio_size" => message("master_curve_size"),
                error => error,
            })?;
        let (data, name) = engine_input(audio.data, audio.name)?;
        let extension = Path::new(&name).extension().unwrap_or_default();
        let copy = folder.join("source").with_extension(extension);
        std::fs::write(&copy, data)?;
        Ok(copy)
    })
    .await
}

/// The smoothed spectrum of a WAV file, in the bands that music fills.
pub(in crate::mastering) fn curve(wav: &Path, work: &Work) -> Result<Curve> {
    let Source { frames, rate, .. } = Source::open(wav)?;
    if frames > MAX_SECONDS * u64::from(rate) {
        return Err(message("master_curve_length"));
    }
    let profile = render::measure(wav, work)?;
    let mut curve = profile
        .spectrum
        .above(FLOOR_DB)
        .within(&profile.clearance.above(CLEARANCE_DB));
    if profile.top < FULL_RANGE {
        curve = curve.below(profile.top);
    }
    if curve.level(BODY).is_none() {
        return Err(message("master_curve_silent"));
    }
    Ok(curve)
}

async fn blocking<T: Send + 'static>(
    task: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(task)
        .await
        .map_err(|error| message(error.to_string()))?
}
