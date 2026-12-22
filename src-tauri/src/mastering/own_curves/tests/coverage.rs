//! Filters leave alone what the songs behind a curve do not tell anything about.
use super::*;
use crate::mastering::curve::{center, edges};

/// The most a filter may change a band the curve does not know, in decibels.
const TOLERANCE: f64 = 0.5;

/// How the samples of a file are stored.
#[derive(Clone, Copy, Debug)]
enum Storage {
    Float,
    Pcm16,
    Dithered,
}

const STORAGES: [Storage; 3] = [Storage::Float, Storage::Pcm16, Storage::Dithered];
/// Around the level where the noise of 16 bits once passed as music, and far from it.
const AMPLITUDES: [f64; 5] = [0.003, 0.063, 0.064, 0.065, 0.8];

/// One second of noise that ends sharply at `cutoff`, like after a codec.
fn cut(rate: u32, cutoff: f64) -> Vec<f64> {
    let mut seed = 7;
    let taps: Vec<f64> = (-400..=400)
        .map(|tap: i32| {
            let (x, turn) = (f64::from(tap), std::f64::consts::PI);
            let share = 2.0 * cutoff / f64::from(rate);
            let sinc = if tap == 0 {
                share
            } else {
                (turn * share * x).sin() / (turn * x)
            };
            let phase = turn * x / 400.0;
            sinc * (0.42 + 0.5 * phase.cos() + 0.08 * (2.0 * phase).cos())
        })
        .collect();
    let noise: Vec<f64> = (0..rate as usize + taps.len())
        .map(|_| noise(&mut seed))
        .collect();
    noise
        .windows(taps.len())
        .map(|window| window.iter().zip(&taps).map(|(a, b)| a * b).sum())
        .collect()
}

/// `samples` through two lowpasses of 6 dB per octave, each darker the closer `dull` is to 1.
fn darkened(samples: &[f64], dull: f64) -> Vec<f64> {
    let mut last = [0.0; 2];
    samples
        .iter()
        .map(|sample| {
            last[0] = dull * last[0] + (1.0 - dull) * sample;
            last[1] = dull * last[1] + (1.0 - dull) * last[0];
            last[1]
        })
        .collect()
}

fn store(path: &Path, rate: u32, samples: &[f64], gain: f64, storage: Storage) {
    let format = match storage {
        Storage::Float => WaveFormat::Float32,
        _ => WaveFormat::Pcm16,
    };
    let mut seed = 99;
    let mut file = std::fs::File::create(path).unwrap();
    header(&mut file, format, samples.len() as u64, rate, 1).unwrap();
    let mut whole = |sample: f64, dither: f64| -> Vec<u8> {
        let dither = dither * 0.5 * (noise(&mut seed) + noise(&mut seed));
        ((sample * 32_767.0 + dither).round() as i16)
            .to_le_bytes()
            .to_vec()
    };
    let bytes: Vec<u8> = samples
        .iter()
        .flat_map(|sample| match storage {
            Storage::Float => ((gain * sample) as f32).to_le_bytes().to_vec(),
            Storage::Pcm16 => whole(gain * sample, 0.0),
            Storage::Dithered => whole(gain * sample, 2.0),
        })
        .collect();
    file.write_all(&bytes).unwrap();
}

/// A dark song with every band, far from the bright references.
fn dark(folder: &Path) -> Profile {
    let path = folder.join("dark.wav");
    write(&path, RATE, 3, 0.1, 0.9);
    measure(&path, &work()).unwrap()
}

/// Presence and air of a master of `profile` towards `levels`.
fn highs(profile: &Profile, levels: Curve, preset: Preset) -> [f64; 2] {
    let options = Options {
        preset,
        ..towards(levels)
    };
    let gains = balance(profile, preset, &options.goal(&profile.spectrum));
    [gains[2], gains[3]]
}

#[test]
fn a_low_sample_rate_never_boosts_the_highs() {
    let folder = tempfile::tempdir().unwrap();
    let profile = dark(folder.path());
    let path = folder.path().join("reference.wav");
    for (rate, complete) in [
        (16_000, false),
        (22_050, false),
        (24_000, false),
        (32_000, false),
        (44_100, true),
        (48_000, true),
    ] {
        write(&path, rate, 3, 0.1, 0.0);
        let levels = curve(&path, &work()).unwrap();
        for preset in [Preset::Balanced, Preset::Warm, Preset::Clear] {
            for amount in [0, 50, 100].map(Amount) {
                let options = Options {
                    preset,
                    style_amount: amount,
                    ..towards(levels)
                };
                for frequency in [8_000.0, 12_000.0, 16_000.0, 19_000.0] {
                    let change = response(&profile, options, frequency);
                    assert!(
                        complete || change.abs() < 0.1,
                        "{rate} {preset:?} {amount:?} {frequency}: {change}"
                    );
                }
            }
        }
        let boost = response(&profile, towards(levels), 16_000.0);
        assert_eq!(boost > 3.0, complete, "{rate}: {boost}");
    }
}

#[test]
fn a_cutoff_is_found_at_every_level_and_in_every_format() {
    let folder = tempfile::tempdir().unwrap();
    let profile = dark(folder.path());
    let path = folder.path().join("reference.wav");
    for cutoff in [5_000.0, 7_000.0, 9_000.0, 11_000.0, 13_000.0, 16_000.0] {
        let bright = cut(RATE, cutoff);
        for samples in [darkened(&bright, 0.5), bright] {
            for storage in STORAGES {
                for amplitude in AMPLITUDES {
                    store(&path, RATE, &samples, amplitude, storage);
                    let levels = curve(&path, &work()).unwrap();
                    let case = format!("{cutoff} {storage:?} {amplitude}");
                    for (center, level) in levels.bands() {
                        let (_, end) = edges(center);
                        assert!(level.is_none() || end < 1.03 * cutoff, "{case} {center}");
                        assert!(level.is_some() || end > 0.97 * cutoff, "{case} {center}");
                    }
                    for preset in [Preset::Balanced, Preset::Warm, Preset::Clear] {
                        assert_eq!(highs(&profile, levels, preset), [0.0; 2], "{case}");
                    }
                }
            }
        }
    }
}

#[test]
fn songs_that_reach_17_kilohertz_count_as_complete() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("reference.wav");
    for (cutoff, complete) in [(16_800.0, false), (17_200.0, true), (19_000.0, true)] {
        let samples = cut(RATE, cutoff);
        for storage in STORAGES {
            for amplitude in AMPLITUDES {
                store(&path, RATE, &samples, amplitude, storage);
                let levels = levels(&curve(&path, &work()).unwrap());
                let highest = levels[BANDS - 1].is_some();
                assert_eq!(highest, complete, "{cutoff} {storage:?} {amplitude}");
            }
        }
    }
}

#[test]
fn dark_songs_with_all_highs_are_not_cut_off() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("reference.wav");
    let bright = {
        write(&path, RATE, 3, 0.1, 0.0);
        measure(&path, &work()).unwrap()
    };
    let mut seed = 5;
    let white: Vec<f64> = (0..RATE).map(|_| noise(&mut seed)).collect();
    for dull in [0.0, 0.5, 0.8, 0.95] {
        let samples = darkened(&white, dull);
        for storage in STORAGES {
            for amplitude in AMPLITUDES {
                store(&path, RATE, &samples, amplitude, storage);
                let case = format!("{dull} {storage:?} {amplitude}");
                let levels = curve(&path, &work()).unwrap();
                assert!(levels.bands().all(|(_, level)| level.is_some()), "{case}");
                if dull > 0.5 {
                    let gains = highs(&bright, levels, Preset::Balanced);
                    assert!(gains[0] < -1.0, "{case} {gains:?}");
                }
            }
        }
    }
}

#[test]
fn a_song_that_ends_early_stays_unchanged_with_its_own_curve() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("song.wav");
    for cutoff in [5_000.0, 11_000.0, 16_000.0, 17_500.0] {
        store(&path, RATE, &cut(RATE, cutoff), 0.1, Storage::Pcm16);
        let levels = Curve::mean(&[curve(&path, &work()).unwrap()]);
        let profile = measure(&path, &work()).unwrap();
        let goal = towards(levels).goal(&profile.spectrum);
        let gains = balance(&profile, Preset::Balanced, &goal);
        assert!(
            gains.iter().all(|gain| gain.abs() < 1e-9),
            "{cutoff} {gains:?}"
        );
    }
}

/// What the preset wants for a band without a level stays out, as the curve cannot know it either.
#[test]
fn a_band_the_song_lacks_is_left_alone() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("song.wav");
    write(&path, 16_000, 3, 0.1, 0.0);
    let profile = measure(&path, &work()).unwrap();
    for rate in [16_000, RATE] {
        write(&path, rate, 3, 0.1, 0.0);
        let levels = curve(&path, &work()).unwrap();
        for preset in [
            Preset::Balanced,
            Preset::Punchy,
            Preset::Warm,
            Preset::Clear,
        ] {
            assert_eq!(highs(&profile, levels, preset)[1], 0.0, "{rate} {preset:?}");
        }
    }
}

/// Every single missing band and every missing end of the curve, with levels far from the song.
#[test]
fn no_filter_changes_a_band_the_curve_does_not_know() {
    let folder = tempfile::tempdir().unwrap();
    let profile = dark(folder.path());
    let own: Vec<f64> = levels(&profile.spectrum).into_iter().flatten().collect();
    let gaps = (0..BANDS)
        .map(|band| band..band + 1)
        .chain((1..13).map(|end| 0..end))
        .chain((19..BANDS).map(|start| start..BANDS));
    for gap in gaps {
        for far in [-30.0, 30.0] {
            let band = |frequency: f64| {
                (0..BANDS)
                    .find(|&band| center(band) == frequency)
                    .expect("the center of a band")
            };
            let target = Curve::through(|frequency| {
                let body = (500.0..=2_500.0).contains(&frequency);
                let far = if body { 0.0 } else { far };
                (!gap.contains(&band(frequency))).then(|| own[band(frequency)] + far)
            });
            for preset in [
                Preset::Balanced,
                Preset::Punchy,
                Preset::Warm,
                Preset::Clear,
            ] {
                let options = Options {
                    preset,
                    ..towards(target)
                };
                let gains = balance(&profile, preset, &options.goal(&profile.spectrum));
                for missing in [edges(center(gap.start)).0, edges(center(gap.end - 1)).1] {
                    let change = filtered(gains, missing);
                    assert!(
                        change.abs() < TOLERANCE,
                        "{gap:?} {far} {preset:?} {gains:?} {missing}: {change}"
                    );
                }
            }
        }
    }
}

/// What the four filters with `gains` do to a tone, in decibels.
fn filtered(gains: [f64; 4], frequency: f64) -> f64 {
    let bands = [
        (Band::Low, 90.0, gains[0]),
        (Band::Mid, 300.0, gains[1]),
        (Band::High, 5_000.0, gains[2]),
        (Band::High, 10_000.0, gains[3]),
    ];
    let rate = f64::from(RATE);
    let turn = std::f64::consts::TAU * frequency / rate;
    let tone: Vec<_> = (0..RATE / 2)
        .map(|frame| [(turn * f64::from(frame)).sin(); 2])
        .collect();
    let mut block = tone.clone();
    for stage in &mut equalizer(&bands, rate) {
        stage.process(&mut block);
    }
    let settled = |block: &[[f64; 2]]| -> f64 {
        block[RATE as usize / 4..]
            .iter()
            .map(|pair| pair[0] * pair[0])
            .sum()
    };
    10.0 * (settled(&block) / settled(&tone)).log10()
}
