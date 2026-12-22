//! Filters leave alone what the songs behind a curve do not tell anything about.
use super::{signals::*, *};
use crate::mastering::curve::{center, edges};

/// The most a filter may change a band the curve does not know, in decibels.
const TOLERANCE: f64 = 0.5;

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
fn a_song_that_ends_early_stays_unchanged_with_its_own_curve() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("song.wav");
    for cutoff in [5_000.0, 11_000.0, 16_000.0, 17_500.0] {
        store(&path, &cut(&white(), cutoff, SHARP), 0.1, Storage::Pcm16);
        let levels = Curve::mean(&[curve(&path, &work()).unwrap()]);
        let profile = measure(&path, &work()).unwrap();
        let goal = towards(levels).goal(&profile);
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
    let own: Vec<f64> = levels(&profile.even.spectrum)
        .into_iter()
        .flatten()
        .collect();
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
                let gains = balance(&profile, preset, &options.goal(&profile));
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
