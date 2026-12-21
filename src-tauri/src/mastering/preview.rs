//! A passage of the master before it is rendered, next to the original at the same loudness.
use super::{
    audio::Source,
    decision::decide,
    excerpt,
    maximizer::CEILING_DB,
    memo::measured,
    profile::Profile,
    render::{measure, run, shaping},
    song_tracks::with_tracks,
    track_plan::ROLES,
    tracks,
    work::Work,
    Options,
};
use crate::{
    error::{message, Result},
    signal::biquad::amplitude,
    state::AppState,
    stems::wave::WaveFormat,
};
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

/// Prepare the passage of song `id` with `options`, see `render`. Only songs whose separated
/// tracks already exist can be heard this way. A new preview cancels the one before, and
/// `request` lets the dialog cancel its own preview with `cancel`.
pub(crate) async fn preview(
    state: &AppState,
    id: &str,
    options: Options,
    request: u64,
) -> Result<Vec<u8>> {
    if !options.valid() {
        return Err(message("stem_parameters"));
    }
    let cancel = state.runtime.cancellation();
    let previous = state
        .master_preview
        .lock()
        .unwrap()
        .replace((request, cancel.clone()));
    if let Some((_, previous)) = previous {
        previous.cancel();
    }
    let result = with_tracks(state, id, cancel, move |audio, tracks, folder, work| {
        render(audio, tracks, folder, options, work)
    })
    .await;
    take(state, request);
    result?.ok_or_else(|| message("master_tracks_missing"))
}

/// Stop preview `request` if it is still being prepared.
pub(crate) fn cancel(state: &AppState, request: u64) {
    if let Some(cancel) = take(state, request) {
        cancel.cancel();
    }
}

/// Forget preview `request` and hand out its cancellation, unless a newer preview replaced it.
fn take(state: &AppState, request: u64) -> Option<CancellationToken> {
    let mut current = state.master_preview.lock().unwrap();
    let ours = current
        .as_ref()
        .is_some_and(|(running, _)| *running == request);
    ours.then(|| current.take())
        .flatten()
        .map(|(_, cancel)| cancel)
}

/// The loudest passage of `source` as it is and with the treatment the master gives its tracks
/// and the whole song, at the same loudness and below the ceiling of the master.
///
/// Returns little-endian bytes: the sample rate as u32, then for every frame the original and the
/// treated stereo frame as four float32 values.
pub(super) fn render(
    source: &Path,
    tracks: &Path,
    folder: &Path,
    options: Options,
    work: &Work,
) -> Result<Vec<u8>> {
    let passage = passage(source, tracks, folder, options, work)?;
    let gains = levels([&passage.heard, &passage.after]);
    pair(passage.rate, [&passage.original, &passage.treated], gains)
}

/// The two versions of a passage as Float32 WAV files with their measurements.
pub(super) struct Passage {
    pub original: PathBuf,
    pub treated: PathBuf,
    rate: u32,
    heard: Profile,
    after: Profile,
}

/// Cut the loudest passage of `source` and its tracks and treat it with `options`. Loudness and
/// limiter are left out, the levels stay as they come. Tracks and song are measured as a whole,
/// so the passage sounds like the master.
pub(super) fn passage(
    source: &Path,
    tracks: &Path,
    folder: &Path,
    options: Options,
    work: &Work,
) -> Result<Passage> {
    let before = measured(source, work)?;
    let decisions = decide(tracks, options, work)?;
    let start = excerpt::loudest(source, work)?;
    let original = folder.join("original.wav");
    let cut = folder.join("passage");
    excerpt::cut(source, &original, start, work)?;
    std::fs::create_dir(&cut)?;
    for role in ROLES {
        excerpt::cut(&role.file(tracks), &role.file(&cut), start, work)?;
    }
    let mixed = tracks::apply(&original, &cut, folder, &decisions, options.spectral, work)?;
    let rate = Source::open(&original)?.rate;
    let treated = folder.join("shaped.wav");
    let stages = shaping(&before, options, true, f64::from(rate));
    let after = run(&mixed, stages, Some((&treated, WaveFormat::Float32)), work)?;
    let heard = measure(&original, work)?;
    Ok(Passage {
        original,
        treated,
        rate,
        heard,
        after,
    })
}

/// Gains that lower the louder version to the quieter one, then both together as far as their
/// true peaks need to stay below the ceiling of the master. Silence keeps its level.
fn levels(profiles: [&Profile; 2]) -> [f64; 2] {
    let matched = match profiles.map(|profile| profile.loudness) {
        [Some(first), Some(second)] => [first.min(second) - first, first.min(second) - second],
        _ => [0.0; 2],
    };
    let peak = (profiles[0].true_peak + matched[0]).max(profiles[1].true_peak + matched[1]);
    let headroom = (CEILING_DB - peak).min(0.0);
    matched.map(|gain| amplitude(gain + headroom))
}

/// Interleave two files of equal length after a header with their rate.
fn pair(rate: u32, files: [&Path; 2], gains: [f64; 2]) -> Result<Vec<u8>> {
    let [first, second] = files.map(Source::read_all);
    let (first, second) = (first?, second?);
    let mut bytes = Vec::with_capacity(4 + first.len() * 16);
    bytes.extend(rate.to_le_bytes());
    for (a, b) in first.iter().zip(&second) {
        let samples = a.map(|sample| sample * gains[0]).into_iter();
        for sample in samples.chain(b.map(|sample| sample * gains[1])) {
            bytes.extend((sample as f32).to_le_bytes());
        }
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(loudness: f64, true_peak: f64) -> Profile {
        Profile {
            loudness: Some(loudness),
            true_peak,
            ..Profile::default()
        }
    }

    /// Loudness and true peak of both versions after `levels`.
    fn heard(profiles: [Profile; 2]) -> [(f64, f64); 2] {
        let gains = levels([&profiles[0], &profiles[1]]).map(|gain| 20.0 * gain.log10());
        [0, 1].map(|side| {
            let profile = &profiles[side];
            (
                profile.loudness.unwrap() + gains[side],
                profile.true_peak + gains[side],
            )
        })
    }

    #[test]
    fn both_versions_sound_equally_loud_below_the_ceiling() {
        for profiles in [
            [profile(-14.0, -3.0), profile(-12.0, -2.5)],
            [profile(-8.0, 0.5), profile(-9.0, 2.5)],
            [profile(-20.0, -1.0), profile(-6.0, 1.0)],
        ] {
            let [(first, first_peak), (second, second_peak)] = heard(profiles);
            assert!((first - second).abs() < 1e-9, "{first} {second}");
            assert!(first_peak.max(second_peak) <= CEILING_DB + 1e-9);
        }
        let [(quiet, _), _] = heard([profile(-14.0, -3.0), profile(-12.0, -2.5)]);
        assert!((quiet + 14.0).abs() < 1e-9, "lowered without need: {quiet}");
    }
}
