use super::*;
use crate::{
    mastering::{
        preview::{self, Part},
        render::render,
        tests::{music, read, write, Studio, RATE},
        Options, TikTok,
    },
    stems::wave::WaveFormat,
};

const SECOND: usize = RATE as usize;

fn silence(seconds: f64) -> Block {
    vec![[0.0; 2]; (seconds * f64::from(RATE)) as usize]
}

fn song(seconds: f64) -> Block {
    music(seconds, RATE, 0.4, 0.2)
}

fn ending(studio: &Studio, song: &Block) -> Ending {
    write(&studio.source(), WaveFormat::Float32, RATE, 2, song);
    Ending::of(&studio.source(), &studio.work).unwrap()
}

/// The proposal for a song of `seconds` whose last part falls by `decibels` a second.
fn proposal(seconds: f64, part: f64, decibels: f64) -> Option<f64> {
    let mut song = song(seconds);
    let first = song.len() - (part * f64::from(RATE)) as usize;
    for (frame, pair) in song[first..].iter_mut().enumerate() {
        let gain = 10_f64.powf(-decibels / 20.0 * frame as f64 / f64::from(RATE));
        *pair = pair.map(|sample| sample * gain);
    }
    ending(&Studio::new(), &song).proposal()
}

fn stereo(fade_out: Option<f64>) -> Options {
    Options {
        tracks: false,
        fade_out,
        ..Options::default()
    }
}

/// Master the source of the studio.
fn master(studio: &Studio, options: Options) -> (Block, Option<f64>) {
    let folder = tempfile::tempdir().unwrap();
    let target = folder.path().join("master.wav");
    let source = studio.source();
    let measured = render(
        &source,
        None,
        folder.path(),
        &target,
        options,
        None,
        &studio.work,
    );
    (read(&target), measured.unwrap().after.loudness)
}

#[test]
fn only_a_song_that_breaks_off_gets_a_proposal() {
    assert_eq!(proposal(40.0, 1.0, 0.0), Some(USUAL), "at full level");
    assert_eq!(proposal(40.0, 3.0, 5.0), Some(2.0), "in a decay");
    assert_eq!(proposal(40.0, 3.0, 20.0), None, "after a decay");
    let studio = Studio::new();
    let stopped = [song(40.0), silence(0.5)].concat();
    assert_eq!(ending(&studio, &stopped).proposal(), None, "in silence");
    assert_eq!(ending(&studio, &silence(40.0)).proposal(), None);
}

#[test]
fn a_short_song_gets_a_short_proposal() {
    assert_eq!(proposal(10.0, 1.0, 0.0), Some(2.5));
    assert_eq!(proposal(1.5, 0.1, 0.0), None);
    assert_eq!(proposal(0.2, 0.1, 0.0), None);
}

#[test]
fn the_ending_is_the_last_audible_moment() {
    let studio = Studio::new();
    let mut noise = silence(3.0);
    noise.iter_mut().for_each(|pair| *pair = [1e-4, -1e-4]);
    let ending = ending(&studio, &[song(30.0), noise].concat());
    assert_eq!(ending.seconds(), 30.0);
    assert_eq!(ending.passage(), 11..31);
}

#[test]
fn a_fade_ends_with_the_song_and_changes_nothing_before_it() {
    let studio = Studio::new();
    let song = [song(12.0), silence(2.0)].concat();
    write(&studio.source(), WaveFormat::Pcm16, RATE, 2, &song);
    let (plain, loudness) = master(&studio, stereo(None));
    let (faded, same) = master(&studio, stereo(Some(4.0)));
    assert_eq!(faded.len(), song.len());
    assert_eq!(faded[..8 * SECOND], plain[..8 * SECOND]);
    assert_eq!(loudness, same);
    let half = 10 * SECOND..10 * SECOND + 100;
    for (faded, plain) in faded[half.clone()].iter().zip(&plain[half]) {
        assert!((faded[0] - plain[0] / 2.0).abs() < 1e-3);
    }
    assert!(faded[12 * SECOND..].iter().all(|pair| *pair == [0.0; 2]));
    assert_eq!(master(&studio, stereo(Some(0.0))).0, plain, "zero is off");
}

#[test]
fn a_fade_longer_than_the_song_begins_with_it_and_silence_has_none() {
    let studio = Studio::new();
    let fade = ending(&studio, &song(2.0)).fade(LONGEST, 0).unwrap();
    assert_eq!(fade.length, 2.0 * f64::from(RATE));
    assert_eq!(master(&studio, stereo(Some(LONGEST))).0.len(), 2 * SECOND);
    assert!(ending(&studio, &silence(2.0)).fade(4.0, 0).is_none());
}

/// Both versions of a preview.
fn heard(studio: &Studio, options: Options, part: Part) -> [Block; 2] {
    let folder = tempfile::tempdir().unwrap();
    let source = studio.source();
    let bytes = preview::render(
        &source,
        None,
        folder.path(),
        options,
        None,
        part,
        &studio.work,
    );
    let samples: Vec<f64> = bytes.unwrap()[12..]
        .as_chunks()
        .0
        .iter()
        .map(|&sample| f64::from(f32::from_le_bytes(sample)))
        .collect();
    [0, 2].map(|side| {
        samples
            .as_chunks::<4>()
            .0
            .iter()
            .map(|frame| [frame[side], frame[side + 1]])
            .collect()
    })
}

#[test]
fn a_preview_of_the_ending_fades_like_the_master_and_then_pauses() {
    let studio = Studio::new();
    write(&studio.source(), WaveFormat::Float32, RATE, 2, &song(30.0));
    for tiktok in [TikTok::Off, TikTok::MonoHighs] {
        let options = |fade_out| Options {
            tiktok,
            ..stereo(fade_out)
        };
        let [original, plain] = heard(&studio, options(None), Part::Ending);
        let [same, faded] = heard(&studio, options(Some(6.0)), Part::Ending);
        assert_eq!(original, same);
        assert_eq!(faded.len(), 20 * SECOND);
        assert!(plain[19 * SECOND - 100][0] != 0.0);
        assert!(plain[19 * SECOND..].iter().all(|pair| *pair == [0.0; 2]));
        let (loud, _) = master(&studio, options(None));
        let (quiet, _) = master(&studio, options(Some(6.0)));
        for frame in (0..19 * SECOND).step_by(97) {
            let (mastered, heard) = (loud[11 * SECOND + frame][0], plain[frame][0]);
            if mastered.abs() > 0.01 && heard.abs() > 0.01 {
                let expected = quiet[11 * SECOND + frame][0] / mastered;
                assert!((faded[frame][0] / heard - expected).abs() < 1e-4, "{frame}");
            }
        }
    }
}

#[test]
fn the_loudest_passage_of_a_short_song_fades_as_well() {
    let studio = Studio::new();
    write(&studio.source(), WaveFormat::Float32, RATE, 2, &song(5.0));
    let [original, faded] = heard(&studio, stereo(Some(2.0)), Part::Loudest);
    assert_eq!(original.len(), 5 * SECOND);
    assert!(faded[5 * SECOND - 1][0].abs() < 1e-6 && original[5 * SECOND - 1][0] != 0.0);
}
