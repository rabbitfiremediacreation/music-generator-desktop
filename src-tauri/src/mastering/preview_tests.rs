//! The preview against the same passage of the master, with synthetic signals.
use super::{
    audio::Block,
    curve::Curve,
    dynamic_eq::{DynamicEq, DynamicEqBand, DynamicEqBands},
    memo::measured,
    preview,
    render::{run, shaping},
    tests::{noise, read, separate, write, Studio, RATE},
    track_plan::Role,
    track_tests::{neutral, only},
    tracks, Amount, Compressor, Options, OwnCurve, Preset, Spectral, TikTok, TrackSettings,
    Transients,
};
use crate::stems::wave::WaveFormat;
use std::f64::consts::TAU;

const SONG_RATE: u32 = 48_000;

/// A sung vowel that stops `pause` seconds before `start`, where loud hiss begins.
fn vowel_pause_hiss(pause: u64, start: u64, seconds: f64) -> Block {
    let mut seed = 9;
    (0..(seconds * f64::from(RATE)) as usize)
        .map(|frame| {
            let time = frame as f64 / f64::from(RATE);
            if time < (start - pause) as f64 {
                [0.4 * (TAU * 220.0 * time).sin() + 0.2 * (TAU * 440.0 * time).sin(); 2]
            } else if time < start as f64 {
                [0.0; 2]
            } else {
                [0.1 * noise(&mut seed), 0.1 * noise(&mut seed)]
            }
        })
        .collect()
}

/// The master without loudness and limiter, as the preview hears it.
fn shaped_master(studio: &Studio, tracks: &std::path::Path, options: Options) -> Block {
    let source = studio.source();
    let before = measured(&source, &studio.work).unwrap();
    let folder = studio.folder.path();
    let (treated, _) =
        tracks::treat(&source, &before, tracks, folder, options, &studio.work).unwrap();
    let shaped = folder.join("shaped-master.wav");
    let stages = shaping(&before, options, true, 0, f64::from(SONG_RATE));
    run(
        &treated,
        stages,
        Some((&shaped, WaveFormat::Float32)),
        &studio.work,
    )
    .unwrap();
    read(&shaped)
}

/// Preview the passage from `start` of a song whose track `role` pauses for `pause` seconds
/// before it, and compare both channels with the same passage of the master.
fn assert_preview_matches_master(role: Role, pause: u64, start: u64, options: Options) {
    let track = vowel_pause_hiss(pause, start, start as f64 + 21.0);
    assert_passage_matches_master(role, &track, start, options);
}

/// Like `assert_preview_matches_master`, for any `track` of 21 seconds more than `start`.
fn assert_passage_matches_master(role: Role, track: &Block, start: u64, options: Options) {
    let seconds = start as f64 + 21.0;
    let song: Block = (0..(seconds * f64::from(SONG_RATE)) as usize)
        .map(|frame| [0.1 * (TAU * 330.0 * frame as f64 / f64::from(SONG_RATE)).sin(); 2])
        .collect();
    assert_passage_of_song_matches_master(&song, role, track, start, options);
}

/// The same for any `song` around the `track`.
fn assert_passage_of_song_matches_master(
    song: &Block,
    role: Role,
    track: &Block,
    start: u64,
    options: Options,
) {
    let studio = Studio::new();
    write(&studio.source(), WaveFormat::Float32, SONG_RATE, 2, song);
    let tracks = separate(&studio, role.name(), track);
    let master = shaped_master(&studio, &tracks, options);
    assert_passage_equals(&studio, Some(&tracks), start, options, &master);
}

/// Compare the passage from `start` with the same one of the shaped `master`.
fn assert_passage_equals(
    studio: &Studio,
    tracks: Option<&std::path::Path>,
    start: u64,
    options: Options,
    master: &Block,
) {
    let folder = studio.folder.path().join("preview");
    std::fs::create_dir(&folder).unwrap();
    let source = studio.source();
    let passage =
        preview::passage(&source, tracks, &folder, options, None, start, &studio.work).unwrap();
    let first = start as usize * SONG_RATE as usize;
    let length = 20 * SONG_RATE as usize;
    let [original, treated] = [&passage.original, &passage.treated].map(|file| read(file));
    assert_eq!(original.len(), length);
    assert_eq!(treated.len(), length);
    assert_eq!(original, read(&studio.source())[first..first + length]);
    let largest = treated
        .iter()
        .zip(&master[first..])
        .flat_map(|(heard, mastered)| [0, 1].map(|side| (heard[side] - mastered[side]).abs()))
        .fold(0.0, f64::max);
    assert!(largest < 1e-6, "{largest}");
}

#[test]
fn a_preview_sounds_like_the_same_passage_of_the_master() {
    let options = Options {
        spectral: Spectral::Strong,
        tracks: true,
        ..Options::default()
    };
    assert_preview_matches_master(Role::Vocals, 0, 6, options);
}

/// A dynamic equalizer that the hiss sets off.
fn against_hiss() -> DynamicEqBands {
    let hiss = DynamicEqBand {
        frequency: 3_000.0,
        q: 1.0,
        threshold: -30.0,
        reduction: 6.0,
    };
    [hiss].into_iter().collect()
}

#[test]
fn a_dynamic_equalizer_sounds_in_the_preview_as_in_the_master() {
    let bands = against_hiss();
    let options = Options {
        spectral: Spectral::Off,
        tracks: true,
        dynamic_eq: DynamicEq {
            song: bands,
            vocals: bands,
            ..DynamicEq::OFF
        },
        ..Options::default()
    };
    assert_preview_matches_master(Role::Vocals, 0, 6, options);
}

#[test]
fn a_slow_compressor_has_forgotten_the_loud_past_in_the_preview_as_well() {
    let slowest = TrackSettings {
        compressor: Compressor {
            threshold: 0.0,
            ratio: 4.0,
            attack_ms: 10.0,
            release_ms: Compressor::RELEASE_MS.1,
        },
        ..neutral()
    };
    let options = Options {
        spectral: Spectral::Off,
        tracks: true,
        treatment: only(Role::Vocals, slowest),
        ..Options::default()
    };
    assert_preview_matches_master(Role::Vocals, 4, 17, options);
}

#[test]
fn shaped_hits_sound_in_the_preview_as_in_the_master() {
    let shaping = TrackSettings {
        transients: Transients {
            attack: Transients::LIMITS.1,
            sustain: Transients::LIMITS.0,
        },
        ..neutral()
    };
    let options = Options {
        preset: Preset::Punchy,
        spectral: Spectral::Off,
        tracks: true,
        treatment: only(Role::Drums, shaping),
        ..Options::default()
    };
    assert_preview_matches_master(Role::Drums, 2, 6, options);
}

/// The body gets louder within the passage, so a wrong position in the song would be heard.
fn assert_controlled_low_end_matches_master(curve: Option<OwnCurve>) {
    let options = Options {
        curve,
        low_end: Amount(100),
        spectral: Spectral::Off,
        tracks: true,
        ..Options::default()
    };
    let start = 9;
    let bass = |rate: u32| -> Block {
        (0..(start as u32 + 21) * rate)
            .map(|frame| {
                let time = f64::from(frame) / f64::from(rate);
                let loud = if (time as u64).is_multiple_of(3) {
                    0.4
                } else {
                    0.1
                };
                [loud * (TAU * 55.0 * time).sin(); 2]
            })
            .collect()
    };
    let song: Block = bass(SONG_RATE)
        .iter()
        .enumerate()
        .map(|(frame, pair)| {
            let time = frame as f64 / f64::from(SONG_RATE);
            let loud = if (13.0..19.0).contains(&time) {
                0.12
            } else {
                0.05
            };
            let body = loud * (TAU * 900.0 * time).sin();
            pair.map(|sample| sample + body)
        })
        .collect();
    let studio = Studio::new();
    write(&studio.source(), WaveFormat::Float32, SONG_RATE, 2, &song);
    let tracks = separate(&studio, Role::Bass.name(), &bass(RATE));
    let [off, on] = [Amount::OFF, options.low_end]
        .map(|low_end| shaped_master(&studio, &tracks, Options { low_end, ..options }));
    let passage = start as usize * SONG_RATE as usize..;
    let largest = off[passage.clone()]
        .iter()
        .zip(&on[passage])
        .map(|(off, on)| (off[0] - on[0]).abs())
        .fold(0.0, f64::max);
    assert!(largest > 0.05, "{largest}");
    assert_passage_of_song_matches_master(&song, Role::Bass, &bass(RATE), start, options);
}

#[test]
fn a_controlled_low_end_sounds_in_the_preview_as_in_the_master() {
    assert_controlled_low_end_matches_master(None);
}

#[test]
fn a_low_end_towards_an_own_curve_sounds_in_the_preview_as_in_the_master() {
    assert_controlled_low_end_matches_master(Some(OwnCurve {
        id: uuid::Uuid::nil(),
        levels: Curve::from_fn(|_| Some(0.0)),
        side: None,
    }));
}

/// Masters as wide as a reference that is wider than any song in these tests.
fn as_wide_as_a_reference() -> Options {
    Options {
        curve: Some(OwnCurve {
            id: uuid::Uuid::nil(),
            levels: Curve::from_fn(|_| Some(0.0)),
            side: Some(-3.0),
        }),
        tracks: true,
        ..Options::default()
    }
}

#[test]
fn the_width_of_a_reference_sounds_in_the_preview_as_in_the_master() {
    assert_preview_matches_master(Role::Other, 0, 6, as_wide_as_a_reference());
}

#[test]
fn a_dynamic_equalizer_and_the_width_of_a_reference_sound_in_the_preview_as_in_the_master() {
    let bands = against_hiss();
    let options = Options {
        dynamic_eq: DynamicEq {
            song: bands,
            other: bands,
            ..DynamicEq::OFF
        },
        ..as_wide_as_a_reference()
    };
    assert_preview_matches_master(Role::Other, 0, 6, options);
}

#[test]
fn an_exciter_sounds_in_the_preview_as_in_the_master() {
    let bands = against_hiss();
    for (exciter, dynamic_eq) in [
        (Amount(50), DynamicEq::OFF),
        (
            Amount(100),
            DynamicEq {
                song: bands,
                ..DynamicEq::OFF
            },
        ),
    ] {
        let options = Options {
            exciter: Some(exciter),
            dynamic_eq,
            ..as_wide_as_a_reference()
        };
        assert_preview_matches_master(Role::Other, 0, 6, options);
    }
}

#[test]
fn shaped_hits_of_the_song_sound_in_the_preview_as_in_the_master() {
    let shaped = Options {
        transients: Transients {
            attack: 4.0,
            sustain: -6.0,
        },
        ..as_wide_as_a_reference()
    };
    let with_everything = Options {
        preset: Preset::Punchy,
        exciter: Some(Amount(50)),
        dynamic_eq: DynamicEq {
            song: against_hiss(),
            ..DynamicEq::OFF
        },
        ..shaped
    };
    for options in [shaped, with_everything] {
        assert_preview_matches_master(Role::Drums, 2, 6, options);
    }
}

/// Here the spectral filter follows the exciter, which must not move its frames.
#[test]
fn an_exciter_on_the_stereo_mix_sounds_in_the_preview_as_in_the_master() {
    let options = Options {
        exciter: Some(Amount(100)),
        spectral: Spectral::Strong,
        low_end: Amount::OFF,
        ..Options::default()
    };
    let studio = Studio::new();
    let mut seed = 5;
    let song: Block = (0..30 * SONG_RATE)
        .map(|frame| {
            let time = f64::from(frame) / f64::from(SONG_RATE);
            let swell = 0.1 + 0.05 * (TAU * 1.5 * time).sin();
            let tone = 0.2 * (TAU * 2_900.0 * time).sin();
            [swell * (noise(&mut seed) + tone), swell * noise(&mut seed)]
        })
        .collect();
    write(&studio.source(), WaveFormat::Float32, SONG_RATE, 2, &song);
    let before = measured(&studio.source(), &studio.work).unwrap();
    let shaped = studio.folder.path().join("shaped-master.wav");
    let stages = shaping(&before, options, false, 0, f64::from(SONG_RATE));
    let target = Some((shaped.as_path(), WaveFormat::Float32));
    run(&studio.source(), stages, target, &studio.work).unwrap();
    assert_passage_equals(&studio, None, 7, options, &read(&shaped));
}

#[test]
fn a_master_for_tiktok_sounds_in_the_preview_as_in_the_master() {
    let options = Options {
        tiktok: TikTok::MonoHighs,
        tracks: true,
        ..Options::default()
    };
    assert_preview_matches_master(Role::Other, 0, 6, options);
}
