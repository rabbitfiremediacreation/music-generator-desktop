//! The preview against the same passage of the master, with synthetic signals.
use super::{
    audio::Block,
    memo::measured,
    preview,
    render::{run, shaping},
    tests::{noise, read, separate, write, Studio, RATE},
    tracks, Options, Spectral,
};
use crate::stems::wave::WaveFormat;
use std::f64::consts::TAU;

const SONG_RATE: u32 = 48_000;
const START: u64 = 6;

/// A sung vowel that stops at `START` when loud hiss begins, as when a word ends in a sibilant.
fn vowel_then_hiss(seconds: f64) -> Block {
    let mut seed = 9;
    (0..(seconds * f64::from(RATE)) as usize)
        .map(|frame| {
            let time = frame as f64 / f64::from(RATE);
            if time < START as f64 {
                [0.4 * (TAU * 220.0 * time).sin() + 0.2 * (TAU * 440.0 * time).sin(); 2]
            } else {
                [0.1 * noise(&mut seed), 0.1 * noise(&mut seed)]
            }
        })
        .collect()
}

/// The master without loudness and limiter, as the preview hears it.
fn shaped_master(studio: &Studio, tracks: &std::path::Path, options: Options) -> Block {
    let source = studio.source();
    let (treated, _) =
        tracks::treat(&source, tracks, studio.folder.path(), options, &studio.work).unwrap();
    let shaped = studio.folder.path().join("shaped-master.wav");
    let before = measured(&source, &studio.work).unwrap();
    let stages = shaping(&before, options, true, f64::from(SONG_RATE));
    run(
        &treated,
        stages,
        Some((&shaped, WaveFormat::Float32)),
        &studio.work,
    )
    .unwrap();
    read(&shaped)
}

#[test]
fn a_preview_sounds_like_the_same_passage_of_the_master() {
    let studio = Studio::new();
    let seconds = START as f64 + 21.0;
    let song: Block = (0..(seconds * f64::from(SONG_RATE)) as usize)
        .map(|frame| [0.1 * (TAU * 330.0 * frame as f64 / f64::from(SONG_RATE)).sin(); 2])
        .collect();
    write(&studio.source(), WaveFormat::Float32, SONG_RATE, 2, &song);
    let tracks = separate(&studio, "vocals", &vowel_then_hiss(seconds));
    let options = Options {
        spectral: Spectral::Strong,
        tracks: true,
        ..Options::default()
    };
    let master = shaped_master(&studio, &tracks, options);
    let folder = studio.folder.path().join("preview");
    std::fs::create_dir(&folder).unwrap();
    let passage = preview::passage_at(
        &studio.source(),
        &tracks,
        &folder,
        options,
        START,
        &studio.work,
    )
    .unwrap();
    let first = START as usize * SONG_RATE as usize;
    let [original, treated] = [&passage.original, &passage.treated].map(|file| read(file));
    assert_eq!(original.len(), 20 * SONG_RATE as usize);
    assert_eq!(
        original,
        read(&studio.source())[first..first + original.len()]
    );
    let largest = treated
        .iter()
        .zip(&master[first..])
        .map(|(heard, mastered)| (heard[0] - mastered[0]).abs())
        .fold(0.0, f64::max);
    assert!(largest < 1e-6, "{largest}");
}
