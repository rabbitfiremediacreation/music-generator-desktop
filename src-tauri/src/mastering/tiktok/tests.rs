use super::{HIGHEST_HZ, MONO_HZ};
use crate::{
    mastering::{
        audio::Block,
        chain::Chain,
        tests::{music, read, write, Studio, RATE},
        track_plan::ROLES,
        LoudnessTarget, Maximizer, Options, Preset, TikTok,
    },
    stems::wave::WaveFormat,
};
use std::f64::consts::TAU;

const LEVELS: [TikTok; 3] = [TikTok::FullStereo, TikTok::MonoHighs, TikTok::Mono];
const MAXIMIZERS: [Maximizer; 4] = [
    Maximizer::Off,
    Maximizer::Adaptive,
    Maximizer::Clip,
    Maximizer::Bands,
];
const PRESETS: [Preset; 4] = [
    Preset::Balanced,
    Preset::Punchy,
    Preset::Warm,
    Preset::Clear,
];

/// The energy of the left and the right channel after the stages of `level`, for a tone that enters
/// them with the amplitudes `gains`.
fn heard(level: TikTok, frequency: f64, rate: f64, gains: [f64; 2]) -> [f64; 2] {
    let mut block: Block = (0..rate as usize / 2)
        .map(|frame| (TAU * frequency * frame as f64 / rate).sin())
        .map(|sample| gains.map(|gain| gain * sample))
        .collect();
    Chain::new(level.stages(rate)).process(&mut block);
    let settled = &block[block.len() / 2..];
    [0, 1].map(|channel| settled.iter().map(|pair| pair[channel].powi(2)).sum())
}

fn decibels(energy: f64, reference: f64) -> f64 {
    10.0 * ((energy + 1e-30) / reference).log10()
}

/// How many decibels the stages of `level` change a tone, in the mid and in the side signal.
fn response(level: TikTok, frequency: f64, rate: f64) -> [f64; 2] {
    [1.0, -1.0].map(|right| {
        let [before, after] =
            [TikTok::Off, level].map(|level| heard(level, frequency, rate, [1.0, right])[0]);
        decibels(after, before)
    })
}

#[test]
fn every_level_leaves_out_what_it_names_at_every_rate() {
    for rate in [44_100.0, 48_000.0, 88_200.0, 96_000.0, 192_000.0] {
        for level in LEVELS {
            let [body, side_body] = response(level, 1_000.0, rate);
            let [highs, side_highs] = response(level, 10_000.0, rate);
            let [edge, _] = response(level, HIGHEST_HZ, rate);
            let [top, _] = response(level, 19_000.0, rate);
            let case = format!("{level:?} at {rate}");
            assert!(body.abs() < 0.1, "{case}: {body}");
            assert!((-1.5..=0.0).contains(&highs), "{case}: {highs}");
            assert!((edge + 6.0).abs() < 0.2, "{case}: {edge}");
            assert!(top < -9.0, "{case}: {top}");
            match level {
                TikTok::FullStereo => {
                    assert!((side_highs - highs).abs() < 0.01, "{case}: {side_highs}");
                }
                TikTok::MonoHighs => {
                    let [_, middle] = response(level, MONO_HZ, rate);
                    assert!(side_body.abs() < 0.1, "{case}: {side_body}");
                    assert!((middle + 6.1).abs() < 0.3, "{case}: {middle}");
                    assert!(side_highs < -24.0, "{case}: {side_highs}");
                }
                _ => assert!(side_body < -200.0, "{case}: {side_body}"),
            }
        }
    }
}

#[test]
fn a_tone_stays_on_its_side() {
    for rate in [16_000.0, 44_100.0, 48_000.0, 96_000.0, 192_000.0] {
        for frequency in [500.0, 1_000.0, 2_000.0, 3_000.0, 4_000.0, 5_000.0, 6_000.0] {
            for level in [TikTok::FullStereo, TikTok::MonoHighs] {
                let [left, quieter] = heard(level, frequency, rate, [1.0, 0.0]);
                let [other, right] = heard(level, frequency, rate, [0.0, 1.0]);
                let case = format!("{level:?} at {frequency} of {rate}");
                assert!(decibels(left, quieter) > 2.0, "{case}: {left} {quieter}");
                assert!(decibels(right, other) > 2.0, "{case}: {right} {other}");
            }
            let [sum, plain] = [TikTok::MonoHighs, TikTok::FullStereo]
                .map(|level| response(level, frequency, rate)[0]);
            assert!(
                (sum - plain).abs() < 1e-3,
                "{frequency} of {rate}: {sum} {plain}"
            );
        }
    }
}

#[test]
fn slow_files_keep_everything_they_hold_but_the_side_signal() {
    for rate in [8_000.0, 11_025.0, 16_000.0, 22_050.0, 32_000.0] {
        for frequency in [500.0, 0.4 * rate] {
            for level in LEVELS {
                let [mid, _] = response(level, frequency, rate);
                assert!(mid.abs() < 1e-3, "{level:?} at {rate}: {mid}");
            }
        }
        let [_, side] = response(TikTok::MonoHighs, 500.0, rate);
        assert!(side.abs() < 0.1, "{rate}: {side}");
    }
    let [_, side] = response(TikTok::MonoHighs, 10_000.0, 32_000.0);
    assert!(side < -24.0, "{side}");
}

#[test]
fn the_optimization_can_only_be_chosen_on_purpose() {
    let stored: Options = serde_json::from_str(r#"{"tracks":false}"#).unwrap();
    assert_eq!(stored.tiktok, TikTok::Off);
    assert!(TikTok::Off.stages(48_000.0).is_empty());
}

fn wide_song(studio: &Studio) -> Block {
    let song = music(3.0, RATE, 0.3, 0.2);
    write(&studio.source(), WaveFormat::Float32, RATE, 2, &song);
    song
}

#[test]
fn a_song_too_quiet_to_measure_is_optimized_as_well() {
    let studio = Studio::new();
    let quiet = music(3.0, RATE, 0.3, 0.2)
        .iter()
        .map(|pair| pair.map(|sample| sample * 1e-4))
        .collect();
    write(&studio.source(), WaveFormat::Float32, RATE, 2, &quiet);
    let master = |tiktok| {
        let options = Options {
            tiktok,
            ..Options::default()
        };
        let (measured, target) = studio.master_with(None, options);
        assert_eq!(measured.before.loudness, None);
        read(&target)
    };
    let mono = master(TikTok::Mono);
    assert!(mono.iter().any(|pair| pair[0] != 0.0));
    assert!(mono.iter().all(|pair| pair[0] == pair[1]));
    assert!((side(&master(TikTok::Off)) - side(&quiet)).abs() < 0.1);
}

/// The energy of the side signal against that of the mid signal, in decibels.
fn side(frames: &Block) -> f64 {
    let energy = |sign: f64| {
        let parts = frames.iter().map(|pair| (pair[0] + sign * pair[1]).powi(2));
        parts.sum::<f64>()
    };
    10.0 * ((energy(-1.0) + 1e-30) / energy(1.0)).log10()
}

#[test]
fn every_level_keeps_the_loudness_and_peaks_of_every_other_setting() {
    let studio = Studio::new();
    wide_song(&studio);
    for (preset, maximizer) in PRESETS.into_iter().zip(MAXIMIZERS) {
        for (loudness, peak) in [
            (LoudnessTarget::Preset, -1.0),
            (LoudnessTarget::Streaming, -1.0),
            (LoudnessTarget::Loud, -2.0),
        ] {
            for tiktok in LEVELS {
                let options = Options {
                    preset,
                    maximizer,
                    loudness,
                    tiktok,
                    ..Options::default()
                };
                let (measured, target) = studio.master_with(None, options);
                assert!(measured.after.true_peak <= peak, "{options:?}");
                if let Some(level) = loudness.level() {
                    let reached = measured.after.loudness.unwrap();
                    assert!((reached - level.loudness).abs() < 0.5, "{options:?}");
                }
                if tiktok == TikTok::Mono {
                    assert!(read(&target).iter().all(|pair| pair[0] == pair[1]));
                }
            }
        }
    }
}

#[test]
fn neither_the_song_nor_its_tracks_are_widened() {
    let studio = Studio::new();
    let song = wide_song(&studio);
    let folder = studio.folder.path().join("tracks");
    std::fs::create_dir(&folder).unwrap();
    for role in ROLES {
        let share = song
            .iter()
            .map(|pair| pair.map(|sample| sample / 4.0))
            .collect();
        write(&role.file(&folder), WaveFormat::Float32, RATE, 2, &share);
    }
    for tracks in [None, Some(folder.as_path())] {
        let width = |tiktok| {
            let options = Options {
                tiktok,
                tracks: tracks.is_some(),
                ..Options::default()
            };
            side(&read(&studio.master_with(tracks, options).1))
        };
        let original = side(&song);
        assert!(width(TikTok::Off) > original + 4.0);
        assert!(width(TikTok::FullStereo) < original + 1.0);
        assert!(width(TikTok::MonoHighs) < width(TikTok::FullStereo));
    }
}
