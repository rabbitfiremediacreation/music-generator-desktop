//! Target curves against real songs. `MUSIC_MASTER_SONGS_QA` names a folder of WAV files, each
//! with an optional text file of the same name that holds style, prompt and caption of the song,
//! one per line.
//! Masters land in `MUSIC_MASTER_SONGS_OUT`.
use super::{
    goal::Goal, plan::balance, proposal::Measure, render::measure, render::render, work::Work,
    Amount, Options, Preset, Style,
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
    let text = std::fs::read_to_string(song.with_extension("txt")).unwrap_or_default();
    Style::detect(text.lines())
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
        let gains = |style, amount| {
            let goal = Goal::new(style, amount, &profile.spectrum);
            decibels(balance(&profile, Preset::Balanced, &goal))
        };
        let deviation = profile.spectrum.deviation(&curve);
        println!(
            "{}\t{style:?}\tmeasured {}\tcurve {}\tneutral {}\tstyle {}\tfull {}\tbands {}",
            song.file_stem().unwrap().to_string_lossy(),
            decibels(measured),
            decibels(target),
            gains(Style::Neutral, Amount::default()),
            gains(style, Amount::default()),
            gains(style, Amount(100)),
            decibels(
                deviation
                    .bands()
                    .map(|(_, level)| level.unwrap_or(f64::NAN))
            ),
        );
    }
}

/// Per song the original (`A`) and masters with "Balanced": with the neutral curve as on `main`
/// (`B`), and with the curve of the detected style at half (`C`) and full amount (`D`). All come
/// from the stereo mix.
#[test]
#[ignore = "needs real songs"]
fn masters_per_style() {
    let out = folder("MUSIC_MASTER_SONGS_OUT");
    let desk = tempfile::tempdir().unwrap();
    for song in songs() {
        let name = song.file_stem().unwrap().to_string_lossy().into_owned();
        let detected = style(&song);
        std::fs::copy(&song, out.join(format!("{name}-A-original.wav"))).unwrap();
        for (letter, style, amount) in [
            ("B", Style::Neutral, Amount(0)),
            ("C", detected, Amount(50)),
            ("D", detected, Amount(100)),
        ] {
            let label = match style {
                Style::Neutral => "balanced-neutral".to_owned(),
                style => format!("balanced-{style:?}-{}", amount.0).to_lowercase(),
            };
            let options = Options {
                style: Some(style),
                style_amount: amount,
                low_end: Amount::OFF,
                ..Options::default()
            };
            let target = out.join(format!("{name}-{letter}-{label}.wav"));
            render(&song, None, desk.path(), &target, options, &work()).unwrap();
        }
    }
}
