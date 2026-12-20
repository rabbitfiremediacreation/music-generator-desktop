use super::*;
use crate::mastering::Spectral;
use std::f64::consts::TAU;

const RATE: f64 = 44_100.0;

/// Steady tones of the given frequency and level.
fn tones(parts: &[(f64, f64)]) -> Block {
    (0..RATE as usize * 4)
        .map(|frame| {
            let time = frame as f64 / RATE;
            let sample = parts
                .iter()
                .map(|(hz, level)| level * (TAU * hz * time).sin())
                .sum();
            [sample, sample / 2.0]
        })
        .collect()
}

/// Level change of one tone in decibels, once the filter has settled.
fn change(spectral: Spectral, song: &Block, hz: f64) -> f64 {
    let mut filtered = song.clone();
    Booming::stage(spectral.settings(), RATE)
        .unwrap()
        .process(&mut filtered);
    let level = |frames: &Block| {
        let settled = frames.iter().enumerate().skip(RATE as usize);
        let (real, imaginary) = settled.fold((0.0, 0.0), |(real, imaginary), (frame, pair)| {
            let (sin, cos) = (TAU * hz * frame as f64 / RATE).sin_cos();
            (real + pair[0] * cos, imaginary + pair[0] * sin)
        });
        10.0 * f64::log10(real * real + imaginary * imaginary)
    };
    level(&filtered) - level(song)
}

#[test]
fn a_booming_note_sinks_and_the_rest_of_the_song_stays() {
    let song = tones(&[(50.0, 0.05), (160.0, 0.3), (440.0, 0.05), (3_000.0, 0.05)]);
    for (spectral, least, most) in [(Spectral::Gentle, 1.5, 4.1), (Spectral::Strong, 4.0, 8.1)] {
        let booming = -change(spectral, &song, 160.0);
        assert!((least..most).contains(&booming), "{spectral:?}: {booming}");
        for hz in [50.0, 440.0, 3_000.0] {
            let rest = change(spectral, &song, hz);
            assert!(rest.abs() < 0.7, "{spectral:?} at {hz} Hz: {rest}");
        }
    }
}

#[test]
fn the_foundation_and_full_tones_keep_their_level() {
    let foundation = [(50.0, 0.4), (200.0, 0.03)];
    let full_tone = [(110.0, 0.2), (220.0, 0.14), (330.0, 0.1), (440.0, 0.07)];
    for (parts, hz) in [(&foundation[..], 50.0), (&full_tone[..], 110.0)] {
        let kept = change(Spectral::Strong, &tones(parts), hz);
        assert!(kept.abs() < 0.3, "{hz} Hz: {kept}");
    }
}
