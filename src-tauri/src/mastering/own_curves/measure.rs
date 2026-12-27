//! Computes an own curve from songs, with the measurement that also decides about a master.
use super::{store::Entry, usable, Curve, BODY};
use crate::{
    audio_decode::{self, MAX_SECONDS},
    error::{message, Error, Result},
    mastering::{audio::Source, profile::Profile, render, separation, work::Work},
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
/// A band this far below the body holds no music, only what a codec or a low sample rate left.
const FLOOR_DB: f64 = -60.0;
/// A band less than this far above the noise of a 16-bit file counts as empty. That noise has a
/// fixed level, so it looks like loud highs once a quiet song is related to its body. Noise that was
/// added twice reaches 3 dB, the highs of songs at a normal level over 40 dB (`real_codecs`).
const CLEARANCE_DB: f64 = 10.0;
/// A song that reaches this many hertz counts as complete, although the highest band ends at 18 kHz.
/// That keeps MP3 files from 160 kbit/s usable, while those with 128 kbit/s end below.
const FULL_RANGE: f64 = 17_000.0;

/// A mono song has no side signal at all. It counts as this narrow, in decibels.
const NARROWEST_DB: f64 = -60.0;

/// What a curve takes from one of its songs.
pub(in crate::mastering) struct Sound {
    pub levels: Curve,
    /// See `Profile::side`.
    pub side: f64,
}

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

/// Measure `references` one after another and store the mean of their curves and their usual width
/// as `name`.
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
    let (mut curves, mut sides) = (Vec::with_capacity(total), Vec::with_capacity(total));
    for (done, reference) in references.iter().enumerate() {
        report(Progress { done, total });
        let Sound { levels, side } = measured(state, reference, cancel).await?;
        curves.push(levels);
        sides.push(side);
    }
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    let mean = Curve::mean(&curves);
    if !usable(&mean) {
        return Err(message("master_curve_disjoint"));
    }
    state.db.add_master_curve(name, &mean, Some(median(sides)))
}

/// The middle of `values`, or the mean of the two in the middle. Unlike a mean of all it stays where
/// most songs lie when one of them is mono.
pub(in crate::mastering) fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let middle = values.len() / 2;
    if values.len().is_multiple_of(2) {
        (values[middle - 1] + values[middle]) / 2.0
    } else {
        values[middle]
    }
}

/// The sound of one song. Every converted file lies in the working folder and disappears with it.
async fn measured(
    state: &AppState,
    reference: &Reference,
    cancel: &CancellationToken,
) -> Result<Sound> {
    let desk = separation::workspace(&state.db.media()?)?;
    let source = match reference {
        Reference::Song(id) => {
            let song = state.db.song(id)?;
            let path = song
                .audio_path()
                .filter(|_| song.status == "done")
                .ok_or_else(|| message("Song audio is unavailable"))?;
            PathBuf::from(path)
        }
        Reference::File(path) => audio_decode::copy(path, desk.path())
            .await
            .map_err(|error| match error {
                Error::Message(code) if code == "audio_size" => message("master_curve_size"),
                error => error,
            })?,
    };
    let wav = audio_decode::to_wav(&state.resources, &source, desk.path(), cancel).await?;
    let work = Work::new(cancel.clone());
    audio_decode::blocking(move || sound(&wav, &work)).await
}

/// The width of a WAV file and its smoothed spectrum, in the bands that music fills.
pub(in crate::mastering) fn sound(wav: &Path, work: &Work) -> Result<Sound> {
    let Source { frames, rate, .. } = Source::open(wav)?;
    if frames > MAX_SECONDS * u64::from(rate) {
        return Err(message("master_curve_length"));
    }
    let Profile { even, side, .. } = render::measure(wav, work)?;
    let mut levels = even
        .spectrum
        .above(FLOOR_DB)
        .within(&even.clearance.above(CLEARANCE_DB));
    if even.top < FULL_RANGE {
        levels = levels.below(even.top);
    }
    if levels.level(BODY).is_none() {
        return Err(message("master_curve_silent"));
    }
    Ok(Sound {
        levels,
        side: side.max(NARROWEST_DB),
    })
}
