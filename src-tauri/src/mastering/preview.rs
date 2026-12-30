//! A passage of the master before it is rendered, next to the original at the same loudness.
use super::{
    audio::{Block, Source},
    decision::{decide, Decision},
    effect::{ensure_usable, Insert, Recipe},
    ending::Ending,
    excerpt, low_end,
    maximizer::CEILING_DB,
    memo::measured,
    plan::GLUE_MS,
    profile::Profile,
    render::{fade, measure, run, shaping},
    resonance::HOP,
    song_tracks::with_song,
    track_plan::{Role, ROLES},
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
use serde::Deserialize;
use std::{
    ops::Range,
    path::{Path, PathBuf},
};

/// Which passage of a song a preview plays.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Part {
    Loudest,
    Ending,
}

/// Prepare `part` of song `id` with `options`, see `render`. Track mode requires existing
/// separated tracks. A newer preview cancels this one, as does `cancel` with the same `request`.
pub(crate) async fn preview(
    state: &AppState,
    id: &str,
    Recipe { options, effect }: Recipe,
    part: Part,
    request: u64,
) -> Result<Vec<u8>> {
    let options = state.db.master_options(id, options)?;
    if let Some(effect) = &effect {
        ensure_usable(&state.db, effect)?;
    }
    let tempo = state.db.song(id)?.tempo();
    let insert = effect.map(|effect| Insert::new(effect, tempo));
    let cancel = state.runtime.cancellation();
    if !state
        .master_preview
        .lock()
        .unwrap()
        .begin(request, cancel.clone())
    {
        return Err(Error::Cancelled);
    }
    let result = with_song(
        state,
        id,
        options.tracks,
        cancel,
        move |audio, tracks, folder, work| {
            if options.tracks && tracks.is_none() {
                return Err(message("master_tracks_missing"));
            }
            render(audio, tracks, folder, options, insert.as_ref(), part, work)
        },
    )
    .await;
    state.master_preview.lock().unwrap().finish(request);
    result
}

/// Stop preview `request`, also if it has not begun yet.
pub(crate) fn cancel(state: &AppState, request: u64) {
    state.master_preview.lock().unwrap().cancel(request);
}

/// The `part` of `source` as it is and with the treatment the master gives its tracks and the
/// whole song, an effect included, at the same loudness and below the ceiling of the master. The
/// fade-out comes after that, as in the master. An ending is followed by a pause.
///
/// Returns little-endian bytes: rate, marker and audio byte count as u32, the interleaved
/// original and treated stereo frames, then 25 stereo peak samples per second for each separated input track, if used.
pub(super) fn render(
    source: &Path,
    tracks: Option<&Path>,
    folder: &Path,
    options: Options,
    insert: Option<&Insert>,
    part: Part,
    work: &Work,
) -> Result<Vec<u8>> {
    let (start, end) = match part {
        Part::Loudest => (excerpt::loudest(source, work)?, None),
        Part::Ending => {
            let Range { start, end } = Ending::of(source, work)?.passage();
            (start, Some(end))
        }
    };
    let mut passage = passage(source, tracks, folder, options, insert, start, work)?;
    if let Some(fade) = fade(source, options, passage.first, work)? {
        let faded = folder.join("faded.wav");
        let target = Some((faded.as_path(), WaveFormat::Float32));
        run(&passage.treated, vec![Box::new(fade)], target, work)?;
        passage.treated = faded;
    }
    let gains = levels([&passage.heard, &passage.after]);
    let mut versions = [&passage.original, &passage.treated]
        .map(|file| Source::read_all(file))
        .into_iter()
        .collect::<Result<Vec<_>>>()?;
    if let Some(end) = end {
        let frames = (end - start) as usize * passage.rate as usize;
        versions
            .iter_mut()
            .for_each(|version| version.resize(frames, [0.0; 2]));
    }
    let mut bytes = pair(passage.rate, [&versions[0], &versions[1]], gains);
    if let Some(tracks) = tracks {
        let frames = (bytes.len() - 12) / 16;
        track_peaks(
            &mut bytes,
            tracks,
            passage.first / u64::from(passage.rate),
            frames,
            passage.rate,
            work,
        )?;
    }
    Ok(bytes)
}

/// The two versions of a passage as Float32 WAV files with their measurements.
pub(super) struct Passage {
    pub original: PathBuf,
    pub treated: PathBuf,
    rate: u32,
    first: u64,
    heard: Profile,
    after: Profile,
}

/// Seconds before a passage that its stages hear at least, so that detectors and filters have
/// settled when it begins, as they have at that moment of the master.
const WARM_UP: u64 = 4;
/// Release times after which a compressor has forgotten what came before, down to e^-16.
const SETTLE: f64 = 16.0;
/// Seconds after a passage that song and tracks keep for the stages that look ahead and for the
/// conversion to the rate of the song.
const LOOK_AHEAD: u64 = 1;

/// Cut the passage of `source` and its tracks from the whole second `start` and treat it with
/// `options`. Loudness, limiter and fade-out are left out, the levels stay as they come. Tracks and song are measured as a whole,
/// so the passage sounds like the master.
pub(super) fn passage(
    source: &Path,
    tracks: Option<&Path>,
    folder: &Path,
    options: Options,
    insert: Option<&Insert>,
    start: u64,
    work: &Work,
) -> Result<Passage> {
    let mut shaped = shape(source, tracks, folder, options, start, work)?;
    if let Some(insert) = insert {
        let inserted = folder.join("inserted.wav");
        insert.send(&shaped.treated, &inserted, shaped.start, work)?;
        shaped.treated = inserted;
    }
    shaped.passage(folder, work)
}

/// The loudest passage as an effect gets it in the master, and its first frame in the song.
/// Without `tracks`, the song is shaped as a whole.
pub(super) fn before_effect(
    source: &Path,
    tracks: Option<&Path>,
    folder: &Path,
    options: Options,
    work: &Work,
) -> Result<(PathBuf, u64)> {
    let start = excerpt::loudest(source, work)?;
    let shaped = shape(source, tracks, folder, options, start, work)?;
    let excerpt = folder.join("excerpt.wav");
    let first = shaped.heard.start;
    excerpt::cut(&shaped.treated, &excerpt, shaped.heard, work)?;
    Ok((excerpt, shaped.start + first))
}

/// A part of the song before and after its treatment, with what comes before the passage.
struct Shaped {
    song: PathBuf,
    treated: PathBuf,
    rate: u32,
    /// Where the part begins in the song, in frames.
    start: u64,
    /// The frames of the part that belong to the passage.
    heard: Range<u64>,
}

/// Treat the passage from the whole second `start`. The stages begin `warm_up` seconds earlier and
/// hear `LOOK_AHEAD` seconds more, which the passage leaves out again. Without tracks
/// the spectral filter hears the song itself, which then begins with one of its frames, as in
/// `cut_tracks`. So the passage matches the master sample by sample, apart from loudness and limiter.
fn shape(
    source: &Path,
    tracks: Option<&Path>,
    folder: &Path,
    options: Options,
    start: u64,
    work: &Work,
) -> Result<Shaped> {
    let before = measured(source, work)?;
    let decisions = match tracks {
        Some(tracks) => decide(tracks, &before, options, work)?,
        None => Vec::new(),
    };
    let rate = Source::open(source)?.rate;
    let from = start.saturating_sub(warm_up(&decisions));
    let seconds = from..start + excerpt::SECONDS + LOOK_AHEAD;
    let mut part = frames(rate, &seconds);
    let begin = part.start + (start - from) * u64::from(rate);
    if tracks.is_none() {
        part.start -= part.start % HOP as u64;
    }
    let song = folder.join("song.wav");
    excerpt::cut(source, &song, part.clone(), work)?;
    let mixed = match tracks {
        Some(tracks) => {
            let cut = folder.join("passage");
            let cut_out = cut_tracks(tracks, &cut, &seconds, work)?;
            tracks::apply(&song, &cut, folder, &decisions, options, cut_out, work)?
        }
        None => song.clone(),
    };
    let treated = folder.join("shaped.wav");
    let stages = shaping(
        &before,
        options,
        tracks.is_some(),
        part.start,
        f64::from(rate),
    );
    run(&mixed, stages, Some((&treated, WaveFormat::Float32)), work)?;
    Ok(Shaped {
        song,
        treated,
        rate,
        start: part.start,
        heard: begin - part.start..begin - part.start + excerpt::SECONDS * u64::from(rate),
    })
}

impl Shaped {
    /// Leave out what comes before the passage, and measure both versions.
    fn passage(self, folder: &Path, work: &Work) -> Result<Passage> {
        let original = folder.join("original.wav");
        let treated = folder.join("heard.wav");
        let first = self.start + self.heard.start;
        excerpt::cut(&self.song, &original, self.heard.clone(), work)?;
        excerpt::cut(&self.treated, &treated, self.heard, work)?;
        Ok(Passage {
            heard: measure(&original, work)?,
            after: measure(&treated, work)?,
            original,
            treated,
            rate: self.rate,
            first,
        })
    }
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

/// Interleave two versions of equal length after a header with their rate.
fn pair(rate: u32, [first, second]: [&Block; 2], gains: [f64; 2]) -> Vec<u8> {
    let length = first.len().min(second.len()) * 16;
    let mut bytes = Vec::with_capacity(12 + length);
    bytes.extend(rate.to_le_bytes());
    bytes.extend(u32::MAX.to_le_bytes());
    bytes.extend((length as u32).to_le_bytes());
    for (a, b) in first.iter().zip(second) {
        let samples = a.map(|sample| sample * gains[0]).into_iter();
        for sample in samples.chain(b.map(|sample| sample * gains[1])) {
            bytes.extend((sample as f32).to_le_bytes());
        }
    }
    bytes
}

const PEAKS_PER_SECOND: u64 = 25;

/// Read the same passage from each separated input, before EQ, compression and fader gain.
fn track_peaks(
    bytes: &mut Vec<u8>,
    tracks: &Path,
    start: u64,
    frames: usize,
    rate: u32,
    work: &Work,
) -> Result<()> {
    let windows = (frames as u64 * PEAKS_PER_SECOND).div_ceil(u64::from(rate));
    let mut peaks = vec![[[0.0_f32; 2]; 4]; windows as usize];
    for (index, role) in [Role::Vocals, Role::Drums, Role::Bass, Role::Other]
        .into_iter()
        .enumerate()
    {
        let mut source = Source::open(&role.file(tracks))?;
        let rate = u64::from(source.rate);
        let first = start * rate;
        source.select(first..first + (windows * rate).div_ceil(PEAKS_PER_SECOND))?;
        let mut block = Block::new();
        let mut frame = 0;
        loop {
            work.check()?;
            source.read(&mut block)?;
            if block.is_empty() {
                break;
            }
            for samples in &block {
                let window = (frame * PEAKS_PER_SECOND / rate) as usize;
                if let Some(window) = peaks.get_mut(window) {
                    for (peak, sample) in window[index].iter_mut().zip(samples) {
                        *peak = peak.max(sample.abs() as f32);
                    }
                }
                frame += 1;
            }
        }
    }
    for peak in peaks.into_iter().flatten().flatten() {
        bytes.extend(peak.to_le_bytes());
    }
    Ok(())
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
