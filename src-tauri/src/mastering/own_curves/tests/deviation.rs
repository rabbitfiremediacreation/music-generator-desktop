//! A song that differs from its reference by a known amount in the highs.
use super::{signals::*, *};
use crate::signal::biquad::{eq, Biquad};

/// Where the highs of the song differ, in hertz.
const SHELF: f64 = 5_000.0;

/// The curve of `reference`, and the same recording with `deviation` decibels more in the highs.
fn apart_by(deviation: f64, reference: &[f64]) -> (Curve, Profile) {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("song.wav");
    store(&path, reference, 0.3, Storage::Float);
    let levels = curve(&path, &work()).unwrap();
    let mut shelf = Biquad::new(eq(Band::High, SHELF, deviation, f64::from(RATE)));
    let song: Vec<f64> = reference
        .iter()
        .map(|&sample| {
            let mut pair = [sample; 2];
            shelf.process(&mut pair);
            pair[0]
        })
        .collect();
    store(&path, &song, 0.1, Storage::Float);
    (levels, measure(&path, &work()).unwrap())
}

/// The share of the deviation that may stay: little at the top. Further down the filters only begin
/// to act, while their gain follows the mean of the whole range.
const LEFT: [(f64, f64); 5] = [
    (3_000.0, 0.55),
    (5_000.0, 0.55),
    (8_000.0, 0.55),
    (12_000.0, 0.15),
    (16_000.0, 0.15),
];

#[test]
fn a_small_deviation_from_the_reference_is_mostly_evened_out_and_never_overshot() {
    for (reference, deviation) in [
        (white(), -2.0),
        (white(), -4.0),
        (pink(&white()), -4.0),
        (darkened(&white(), 0.8), 2.0),
        (darkened(&white(), 0.8), 4.0),
    ] {
        let (levels, song) = apart_by(deviation, &reference);
        for (frequency, most) in LEFT {
            let before = filtered([0.0, 0.0, deviation, 0.0], frequency);
            let left = 1.0 + response(&song, towards(levels), frequency) / before;
            assert!(
                (0.0..most).contains(&left),
                "{deviation} at {frequency} Hz: {left}"
            );
        }
    }
}

#[test]
fn a_large_deviation_is_evened_out_up_to_the_limit_of_preset_and_strength() {
    for (reference, deviation, limits) in [
        (white(), -12.0, [[3.0, 2.0], [4.5, 3.5], [6.0, 5.0]]),
        (
            darkened(&white(), 0.8),
            12.0,
            [[0.0, 0.0], [-1.5, -1.5], [-3.0, -3.0]],
        ),
    ] {
        let (levels, song) = apart_by(deviation, &reference);
        for (amount, limit) in [0, 50, 100].into_iter().zip(limits) {
            let options = Options {
                style_amount: Amount(amount),
                ..towards(levels)
            };
            let gains = balance(&song, Preset::Balanced, &options.goal(&song));
            for (gain, limit) in gains[2..].iter().zip(limit) {
                assert!((gain - limit).abs() < 1e-9, "{amount} %: {gains:?}");
            }
        }
    }
}
