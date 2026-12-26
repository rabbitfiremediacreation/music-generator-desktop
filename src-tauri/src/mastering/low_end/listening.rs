//! The control of the low end on real songs. Each folder in `MUSIC_MASTER_TRACKS_QA` holds
//! `original.wav`, optionally the four tracks, and optionally `song.txt` with style, prompt and
//! caption, one per line. The masters land in `MUSIC_MASTER_TRACKS_OUT`.
use super::*;
use crate::mastering::{
    audio::Source,
    listening::songs,
    memo::measured,
    render::render,
    track_plan::{Role, ROLES},
    work::Work,
    Amount, Style,
};
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

/// Median, 95th percentile and highest reduction in decibels that `file` gets.
fn reductions(file: &Path, settings: &Settings) -> [f64; 3] {
    let mut source = Source::open(file).unwrap();
    let mut stage = LowEnd::new(settings.clone(), 0, f64::from(source.rate));
    let (mut block, mut taken) = (Block::new(), Vec::new());
    loop {
        source.read(&mut block).unwrap();
        if block.is_empty() {
            break;
        }
        taken.extend(block.iter().map(|pair| stage.reduction(*pair)));
    }
    taken.sort_by(f64::total_cmp);
    [0.5, 0.95, 1.0].map(|share| taken[((taken.len() - 1) as f64 * share) as usize])
}

/// Per song its level against the target curve and what the control takes away at 100 %. With
/// `MUSIC_MASTER_TRACKS_OUT` also its masters with the control at 0, 50 and 100 %.
#[test]
#[ignore = "needs real songs"]
fn low_end_of_real_songs() {
    let out = std::env::var_os("MUSIC_MASTER_TRACKS_OUT").map(PathBuf::from);
    for song in songs() {
        let work = Work::new(CancellationToken::new());
        let name = song.file_name().unwrap().to_string_lossy().into_owned();
        let source = song.join("original.wav");
        let text = std::fs::read_to_string(song.join("song.txt")).unwrap_or_default();
        let style = Style::detect(text.lines());
        let separated = ROLES.iter().all(|role| role.file(&song).is_file());
        let options = |amount| Options {
            style: Some(style),
            tracks: separated,
            low_end: Amount(amount),
            ..Options::default()
        };
        let profile = measured(&source, &work).unwrap();
        let Some(settings) = Settings::new(&profile, options(100)) else {
            continue;
        };
        println!(
            "{name}\t{style:?}\tlevel {:+.1}\ttarget {:+.1}\tsong {:.1?}\tbass {:.1?}",
            profile.low.unwrap().level,
            style.curve().level(RANGE).unwrap(),
            reductions(&source, &settings),
            separated.then(|| reductions(&Role::Bass.file(&song), &settings)),
        );
        let Some(out) = &out else { continue };
        for (letter, amount) in [("B", 0), ("C", 50), ("D", 100)] {
            let folder = tempfile::tempdir().unwrap();
            let target = out.join(format!("{name}-{letter}-{amount}.wav"));
            let tracks = separated.then_some(song.as_path());
            render(
                &source,
                tracks,
                folder.path(),
                &target,
                options(amount),
                None,
                &work,
            )
            .unwrap();
        }
    }
}
