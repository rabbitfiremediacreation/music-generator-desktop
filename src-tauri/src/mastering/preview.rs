//! A passage of the master before it is rendered, next to the original at the same loudness.
use super::{
    audio::Source,
    decision::decide,
    excerpt,
    memo::measured,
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
use std::path::Path;

/// Prepare the passage of song `id` with `options`, see `render`. Only songs whose separated
/// tracks already exist can be heard this way.
pub(crate) async fn preview(state: &AppState, id: &str, options: Options) -> Result<Vec<u8>> {
    if !options.valid() {
        return Err(message("stem_parameters"));
    }
    with_tracks(state, id, move |audio, tracks, folder, work| {
        render(audio, tracks, folder, options, work)
    })
    .await?
    .ok_or_else(|| message("master_tracks_missing"))
}

/// The loudest passage of `source` as it is and with the treatment the master gives its tracks
/// and the whole song. Loudness and limiter are left out, because the comparison evens out the
/// loudness anyway. Tracks and song are measured as a whole, so the passage sounds like the master.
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
    let before = measured(source, work)?;
    let decisions = decide(tracks, options, work)?;
    let start = excerpt::loudest(source)?;
    let original = folder.join("original.wav");
    let passage = folder.join("passage");
    excerpt::cut(source, &original, start)?;
    std::fs::create_dir(&passage)?;
    for role in ROLES {
        excerpt::cut(&role.file(tracks), &role.file(&passage), start)?;
    }
    let treated = tracks::apply(
        &original,
        &passage,
        folder,
        &decisions,
        options.spectral,
        work,
    )?;
    let rate = Source::open(&original)?.rate;
    let shaped = folder.join("shaped.wav");
    let stages = shaping(&before, options, true, f64::from(rate));
    let after = run(&treated, stages, Some((&shaped, WaveFormat::Float32)), work)?;
    let heard = measure(&original, work)?;
    let gains = levels([heard.loudness, after.loudness]);
    pair(rate, [&original, &shaped], gains)
}

/// Gains that lower the louder version to the quieter one. Silence keeps its level.
fn levels(loudness: [Option<f64>; 2]) -> [f64; 2] {
    match loudness {
        [Some(first), Some(second)] => {
            let quieter = first.min(second);
            [first, second].map(|loudness| amplitude(quieter - loudness))
        }
        _ => [1.0; 2],
    }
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
