use super::*;
use crate::mastering::{
    chain::Chain, profile::Profile, tests::noise, track_plan::Role, track_tests::neutral, Spectral,
};
use std::f64::consts::TAU;

const RATE: f64 = 44_100.0;
/// A burst of sibilance every 400 ms that lasts 80 ms.
const PERIOD: usize = RATE as usize * 2 / 5;
const BURST: usize = RATE as usize * 2 / 25;

/// A sung vowel on 220 Hz whose partials fall by 6 dB per octave up to 10 kHz, so the voice is
/// bright but its highs stay far below its body.
fn vowel(frames: usize) -> Block {
    (0..frames)
        .map(|frame| {
            let time = frame as f64 / RATE;
            let sample: f64 = (1..=45)
                .map(|partial| f64::from(partial))
                .map(|partial| 0.1 / partial * (TAU * 220.0 * partial * time).sin())
                .sum();
            [sample, 0.8 * sample]
        })
        .collect()
}

/// Hiss above about 5 kHz, at `level` while a burst lasts and silent in between.
fn sibilants(frames: usize, level: f64) -> Block {
    let mut seed = 5;
    let mut filters = [5_000.0, 6_000.0].map(|hz| Biquad::new(eq(Band::HighPass, hz, 0.0, RATE)));
    (0..frames)
        .map(|frame| {
            let mut pair = [noise(&mut seed), noise(&mut seed)];
            filters
                .iter_mut()
                .for_each(|filter| filter.process(&mut pair));
            let on = frame % PERIOD < BURST;
            pair.map(|sample| if on { level * sample } else { 0.0 })
        })
        .collect()
}

fn sum(first: &Block, second: &Block) -> Block {
    first
        .iter()
        .zip(second)
        .map(|(a, b)| [a[0] + b[0], a[1] + b[1]])
        .collect()
}

fn deessed(voice: &Block) -> Block {
    let mut processed = voice.clone();
    Deesser::stage(Spectral::Strong.deesser(), RATE)
        .unwrap()
        .process(&mut processed);
    processed
}

/// Level in decibels above `hz` of the frames where `inside` holds, after the first second.
fn level(frames: &Block, hz: f64, inside: impl Fn(usize) -> bool) -> f64 {
    let mut filter = Biquad::new(eq(Band::HighPass, hz, 0.0, RATE));
    let mut sum = 0.0;
    for (frame, pair) in frames.iter().enumerate() {
        let mut pair = *pair;
        filter.process(&mut pair);
        if frame >= RATE as usize && inside(frame) {
            sum += pair[0] * pair[0] + pair[1] * pair[1];
        }
    }
    10.0 * sum.max(1e-30).log10()
}

#[test]
fn sibilant_bursts_sink_and_the_vowel_between_them_stays() {
    let frames = RATE as usize * 4;
    let voice = sum(&vowel(frames), &sibilants(frames, 0.3));
    let processed = deessed(&voice);
    let burst = |frame: usize| frame % PERIOD < BURST;
    let lowered = level(&voice, 5_000.0, burst) - level(&processed, 5_000.0, burst);
    assert!((3.0..6.1).contains(&lowered), "{lowered}");
    let later = |frame: usize| frame % PERIOD > BURST + RATE as usize / 5;
    for hz in [20.0, 5_000.0] {
        let kept = level(&processed, hz, later) - level(&voice, hz, later);
        assert!(kept.abs() < 0.1, "{hz} Hz: {kept}");
    }
}

#[test]
fn a_bright_voice_without_sibilance_stays_almost_untouched() {
    let frames = RATE as usize * 3;
    let breath = sibilants(frames, 0.01);
    let voice = sum(&vowel(frames), &breath);
    let processed = deessed(&voice);
    let everywhere = |_| true;
    for (hz, most) in [(20.0, 0.01), (5_000.0, 0.2)] {
        let kept = level(&processed, hz, everywhere) - level(&voice, hz, everywhere);
        assert!(kept.abs() < most, "{hz} Hz: {kept}");
    }
}

#[test]
fn only_the_strong_filter_deesses() {
    assert_eq!(Spectral::Off.deesser(), None);
    assert_eq!(Spectral::Gentle.deesser(), None);
    assert!(Spectral::Strong.deesser().is_some());
}

/// Level change above 5 kHz during the bursts through all stages `role` gets with "Strong".
fn through(role: Role) -> f64 {
    let frames = RATE as usize * 3;
    let voice = sum(&vowel(frames), &sibilants(frames, 0.3));
    let stages = role.stages(&Profile::default(), &neutral(), 0.0, Spectral::Strong, RATE);
    let mut chain = Chain::new(stages);
    let mut processed = voice.clone();
    processed.extend(vec![[0.0; 2]; chain.latency()]);
    chain.process(&mut processed);
    let burst = |frame: usize| frame % PERIOD < BURST;
    level(&processed, 5_000.0, burst) - level(&voice, 5_000.0, burst)
}

#[test]
fn among_the_tracks_only_the_vocals_are_deessed() {
    let vocals = through(Role::Vocals);
    let drums = through(Role::Drums);
    assert!(vocals < -3.0, "{vocals}");
    assert!(drums > -1.0, "{drums}");
}
