//! Filters leave alone what the songs behind a curve do not tell anything about.
use super::*;
use crate::mastering::curve::center;

/// The most a filter may change a band the curve does not know, in decibels.
const TOLERANCE: f64 = 0.5;

/// Mono noise that ends sharply at `cutoff`, like after a codec.
fn write_cut(path: &Path, rate: u32, cutoff: f64) {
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
    let mut file = std::fs::File::create(path).unwrap();
    header(&mut file, WaveFormat::Float32, u64::from(rate), rate, 1).unwrap();
    let samples: Vec<u8> = noise
        .windows(taps.len())
        .take(rate as usize)
        .flat_map(|window| {
            let sum: f64 = window.iter().zip(&taps).map(|(a, b)| a * b).sum();
            ((0.1 * sum) as f32).to_le_bytes()
        })
        .collect();
    file.write_all(&samples).unwrap();
}

/// A dark song with every band, far from the bright references.
fn dark(folder: &Path) -> Profile {
    let path = folder.join("dark.wav");
    write(&path, RATE, 3, 0.1, 0.9);
    measure(&path, &work()).unwrap()
}

#[test]
fn highs_that_end_early_are_never_boosted() {
    let folder = tempfile::tempdir().unwrap();
    let profile = dark(folder.path());
    let path = folder.path().join("reference.wav");
    let mut references = Vec::new();
    for rate in [16_000, 22_050, 24_000, 32_000] {
        write(&path, rate, 3, 0.1, 0.0);
        references.push((rate, curve(&path, &work()).unwrap()));
    }
    for cutoff in [5_000, 9_000, 11_000, 13_000, 15_000, 16_000, 17_000] {
        write_cut(&path, RATE, f64::from(cutoff));
        references.push((cutoff, curve(&path, &work()).unwrap()));
    }
    for (end, levels) in references {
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
                        change.abs() < 0.1,
                        "{end} {preset:?} {amount:?} {frequency}: {change}"
                    );
                }
            }
        }
    }
    for rate in [44_100, 48_000] {
        write(&path, rate, 3, 0.1, 0.0);
        let levels = curve(&path, &work()).unwrap();
        assert!(
            response(&profile, towards(levels), 16_000.0) > 3.0,
            "{rate}"
        );
    }
}

#[test]
fn a_song_that_ends_early_stays_unchanged_with_its_own_curve() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("song.wav");
    for cutoff in [5_000.0, 11_000.0, 16_000.0, 17_500.0] {
        write_cut(&path, RATE, cutoff);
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
                for missing in [gap.start, gap.end - 1] {
                    let change = filtered(gains, center(missing));
                    assert!(
                        change.abs() < TOLERANCE,
                        "{gap:?} {far} {preset:?} {gains:?} {}: {change}",
                        center(missing)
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
