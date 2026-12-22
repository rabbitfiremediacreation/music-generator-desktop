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

/// How many decibels the stages of `level` change a tone, in the mid and in the side signal.
fn response(level: TikTok, frequency: f64, rate: f64) -> [f64; 2] {
    [1.0, -1.0].map(|right| {
        let mut block: Block = (0..rate as usize / 2)
            .map(|frame| (TAU * frequency * frame as f64 / rate).sin())
            .map(|sample| [sample, right * sample])
            .collect();
        let energy = |block: &Block| {
            let settled = &block[block.len() / 2..];
            settled.iter().map(|pair| pair[0] * pair[0]).sum::<f64>()
        };
        let before = energy(&block);
        Chain::new(level.stages(rate)).process(&mut block);
        10.0 * ((energy(&block) + 1e-30) / before).log10()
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
fn slow_files_keep_everything_they_hold_but_the_side_signal() {
    for rate in [8_000.0, 11_025.0, 16_000.0, 22_050.0, 32_000.0] {
        for frequency in [500.0, 0.4 * rate] {
            for level in LEVELS {
                let [mid, _] = response(level, frequency, rate);
                assert!(mid.abs() < 1e-9, "{level:?} at {rate}: {mid}");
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
