//! A passage of the master before it is rendered, next to the original at the same loudness.
use super::{
    audio::Source,
    decision::{decide, Decision},
    excerpt, low_end,
    maximizer::CEILING_DB,
    memo::measured,
    plan::GLUE_MS,
    profile::Profile,
    render::{measure, run, shaping},
    resonance::HOP,
    song_tracks::with_tracks,
    track_plan::ROLES,
    tracks::{self, Cut},
    transients,
    work::Work,
    Options,
};
use crate::{
    error::{message, Error, Result},
    signal::biquad::amplitude,
    state::AppState,
    stems::wave::WaveFormat,
};
use std::{
    ops::Range,
    path::{Path, PathBuf},
};

/// Prepare the passage of song `id` with `options`, see `render`. Only songs whose separated
/// tracks already exist can be heard this way. A newer preview cancels this one, so does `cancel`
/// with the same `request`, even before it begins.
pub(crate) async fn preview(
    state: &AppState,
    id: &str,
    options: Options,
    request: u64,
) -> Result<Vec<u8>> {
    let options = state.db.resolve_curve(options)?;
    if !options.valid() {
        return Err(message("stem_parameters"));
    }
    let options = options.for_song(&state.db.song(id)?);
    let cancel = state.runtime.cancellation();
    if !state
        .master_preview
        .lock()
        .unwrap()
        .begin(request, cancel.clone())
    {
        return Err(Error::Cancelled);
    }
    let result = with_tracks(state, id, cancel, move |audio, tracks, folder, work| {
        render(audio, tracks, folder, options, work)
    })
    .await;
    state.master_preview.lock().unwrap().finish(request);
    result?.ok_or_else(|| message("master_tracks_missing"))
}

/// Stop preview `request`, also if it has not begun yet.
pub(crate) fn cancel(state: &AppState, request: u64) {
    state.master_preview.lock().unwrap().cancel(request);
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

/// Seconds before a passage that its stages hear at least, so that detectors and filters have
/// settled when it begins, as they have at that moment of the master.
const WARM_UP: u64 = 4;
/// Release times after which a compressor has forgotten what came before, down to e^-16.
const SETTLE: f64 = 16.0;
/// Seconds after a passage that the tracks keep for the filters that look ahead and for the
/// conversion to the rate of the song.
const LOOK_AHEAD: u64 = 1;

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
    let start = excerpt::loudest(source, work)?;
    passage_at(source, tracks, folder, options, start, work)
}

/// Like `passage`, from the whole second `start`. The stages begin `warm_up` seconds earlier and
/// the tracks end `LOOK_AHEAD` seconds later, which the passage leaves out again. So it matches
/// the master sample by sample, apart from loudness and limiter.
pub(super) fn passage_at(
    source: &Path,
    tracks: &Path,
    folder: &Path,
    options: Options,
    start: u64,
    work: &Work,
) -> Result<Passage> {
    let before = measured(source, work)?;
    let decisions = decide(tracks, &before, options, work)?;
    let rate = Source::open(source)?.rate;
    let from = start.saturating_sub(warm_up(&decisions));
    let seconds = from..start + excerpt::SECONDS;
    let song = folder.join("song.wav");
    excerpt::cut(source, &song, frames(rate, &seconds), work)?;
    let cut = folder.join("passage");
    let part = cut_tracks(tracks, &cut, &(from..seconds.end + LOOK_AHEAD), work)?;
    let mixed = tracks::apply(
        &song,
        &cut,
        folder,
        &decisions,
        options.spectral,
        part,
        work,
    )?;
    let shaped = folder.join("shaped.wav");
    let stages = shaping(&before, options, true, f64::from(rate));
    run(&mixed, stages, Some((&shaped, WaveFormat::Float32)), work)?;
    let heard = (start - from) * u64::from(rate)..u64::MAX;
    let original = folder.join("original.wav");
    let treated = folder.join("heard.wav");
    excerpt::cut(&song, &original, heard.clone(), work)?;
    excerpt::cut(&shaped, &treated, heard, work)?;
    Ok(Passage {
        heard: measure(&original, work)?,
        after: measure(&treated, work)?,
        original,
        treated,
        rate,
    })
}

/// Seconds the stages hear before a passage: long enough for the slowest compressor of the tracks
/// and of the whole song, the transient shaper and the control of the low end to settle, and never shorter than `WARM_UP`.
fn warm_up(decisions: &[Decision]) -> u64 {
    let longest = decisions.iter().filter_map(Decision::release_ms).fold(
        GLUE_MS.1.max(transients::DECAY_MS).max(low_end::RISE_MS),
        f64::max,
    );
    ((SETTLE * longest / 1000.0).ceil() as u64).max(WARM_UP)
}

/// The frames of `seconds` at `rate`.
fn frames(rate: u32, seconds: &Range<u64>) -> Range<u64> {
    seconds.start * u64::from(rate)..seconds.end * u64::from(rate)
}

/// Cut the tracks for `seconds` into `folder`. They begin a little earlier, where the spectral
/// filter of the whole track starts a frame, so that its frames fall on the same samples as in
/// the master.
fn cut_tracks(tracks: &Path, folder: &Path, seconds: &Range<u64>, work: &Work) -> Result<Cut> {
    std::fs::create_dir(folder)?;
    let rate = Source::open(&ROLES[0].file(tracks))?.rate;
    let wanted = frames(rate, seconds);
    let lead = wanted.start % HOP as u64;
    for role in ROLES {
        let range = wanted.start - lead..wanted.end;
        excerpt::cut(&role.file(tracks), &role.file(folder), range, work)?;
    }
    Ok(Cut {
        start: wanted.start - lead,
        lead,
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
