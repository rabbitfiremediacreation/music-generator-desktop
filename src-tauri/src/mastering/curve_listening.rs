//! Target curves against real songs. `MUSIC_MASTER_SONGS_QA` names a folder of WAV files, each
//! with an optional text file of the same name that holds the style and prompt of the song.
//! Masters land in `MUSIC_MASTER_SONGS_OUT`.
use super::{
    plan::balance, proposal::Measure, render::measure, render::render, work::Work, Options, Preset,
    Style,
};
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

const MEASURES: [Measure; 4] = [
    Measure::Bass,
    Measure::Warmth,
    Measure::Presence,
    Measure::Air,
];

fn folder(variable: &str) -> PathBuf {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("{variable} is missing"))
}

fn songs() -> Vec<PathBuf> {
    let mut songs: Vec<_> = std::fs::read_dir(folder("MUSIC_MASTER_SONGS_QA"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "wav"))
        .collect();
    songs.sort();
    songs
}

/// The style the app detects from the text next to `song`.
fn style(song: &Path) -> Style {
    Style::detect(&std::fs::read_to_string(song.with_extension("txt")).unwrap_or_default())
}

fn work() -> Work {
    Work::new(CancellationToken::new())
}

fn decibels(values: impl IntoIterator<Item = f64>) -> String {
    values
        .into_iter()
        .map(|value| format!("{value:+.1}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Per song: the detected style, bass, warmth, presence and air against the target curve of that
/// style, the gains of "Balanced" with the neutral and with that curve, and the deviation from the
/// curve in every third of an octave.
#[test]
#[ignore = "needs real songs"]
fn target_curves_of_real_songs() {
    for song in songs() {
        let profile = measure(&song, &work()).unwrap();
        let style = style(&song);
        let curve = style.curve();
        let measured = MEASURES.map(|measure| measure.of(&profile));
        let target = MEASURES.map(|measure| curve.level(measure.range()).unwrap());
        let gains = |style| {
            let options = Options {
                style: Some(style),
                ..Options::default()
            };
            decibels(balance(&profile, options))
        };
        let deviation = profile.spectrum.deviation(&curve);
        println!(
            "{}\t{style:?}\tmeasured {}\tcurve {}\tneutral {}\tstyle {}\tbands {}",
            song.file_stem().unwrap().to_string_lossy(),
            decibels(measured),
            decibels(target),
            gains(Style::Neutral),
            gains(style),
            decibels(
                deviation
                    .bands()
                    .map(|(_, level)| level.unwrap_or(f64::NAN))
            ),
        );
    }
}

/// Per song the original (`A`), the master of "Balanced" with the neutral curve as on `main`
/// (`B`) and with the curve of the detected style (`C`), and the same with "Punchy" (`D`, `E`),
/// whose bass has room to move. All come from the stereo mix.
#[test]
#[ignore = "needs real songs"]
fn masters_for_listening() {
    let out = folder("MUSIC_MASTER_SONGS_OUT");
    let desk = tempfile::tempdir().unwrap();
    for song in songs() {
        let name = song.file_stem().unwrap().to_string_lossy().into_owned();
        let detected = style(&song);
        std::fs::copy(&song, out.join(format!("{name}-A-original.wav"))).unwrap();
        for (letter, preset, style) in [
            ("B", Preset::Balanced, Style::Neutral),
            ("C", Preset::Balanced, detected),
            ("D", Preset::Punchy, Style::Neutral),
            ("E", Preset::Punchy, detected),
        ] {
            let label = format!("{preset:?}-{style:?}").to_lowercase();
            let options = Options {
                preset,
                style: Some(style),
                ..Options::default()
            };
            let target = out.join(format!("{name}-{letter}-{label}.wav"));
            render(&song, None, desk.path(), &target, options, &work()).unwrap();
        }
    }
}
