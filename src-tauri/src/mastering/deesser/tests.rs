use super::*;
use crate::mastering::{tests::noise, Spectral};
use std::f64::consts::TAU;

const RATE: f64 = 44_100.0;
/// A burst of sibilance every 400 ms that lasts 80 ms.
const PERIOD: usize = RATE as usize * 2 / 5;
const BURST: usize = RATE as usize * 2 / 25;

/// A sung tone whose partials fall by 6 dB per octave up to 10 kHz, so the voice is bright but
/// its highs stay far below its body.
fn sung(fundamental: f64, frames: usize) -> Block {
    let partials = (10_000.0 / fundamental) as u32;
    (0..frames)
        .map(|frame| {
            let time = frame as f64 / RATE;
            let sample: f64 = (1..=partials)
                .map(f64::from)
                .map(|partial| 0.1 / partial * (TAU * fundamental * partial * time).sin())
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

fn deessed(voice: &Block, rate: f64) -> Block {
    let mut processed = voice.clone();
    Deesser::stage(Spectral::Strong.deesser(), rate)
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
    let voice = sum(&sung(220.0, frames), &sibilants(frames, 0.3));
    let processed = deessed(&voice, RATE);
    let burst = |frame: usize| frame % PERIOD < BURST;
    let lowered = level(&voice, 5_000.0, burst) - level(&processed, 5_000.0, burst);
    assert!((2.5..6.1).contains(&lowered), "{lowered}");
    let later = |frame: usize| frame % PERIOD > BURST + RATE as usize / 5;
    for hz in [20.0, 5_000.0] {
        let kept = level(&processed, hz, later) - level(&voice, hz, later);
        assert!(kept.abs() < 0.01, "{hz} Hz: {kept}");
    }
}

#[test]
fn bright_voices_without_sibilance_stay_untouched() {
    let frames = RATE as usize * 3;
    for fundamental in [220.0, 660.0] {
        let voice = sum(&sung(fundamental, frames), &sibilants(frames, 0.01));
        let processed = deessed(&voice, RATE);
        let everywhere = |_| true;
        for hz in [20.0, 5_000.0] {
            let kept = level(&processed, hz, everywhere) - level(&voice, hz, everywhere);
            assert!(
                kept.abs() < 0.05,
                "{fundamental} Hz voice above {hz} Hz: {kept}"
            );
        }
    }
}

/// How much a faint tone at `hz` changes, in decibels, while a steady tone at 12 kHz over a
/// 200 Hz tone of `body` makes the de-esser work. The faint tone does not move the detector, so
/// the difference it makes is its own way through the de-esser.
fn response(hz: f64, body: f64, rate: f64) -> f64 {
    let frames = (rate * 1.5) as usize;
    let tone = |frame: usize, hz: f64| (TAU * hz * frame as f64 / rate).sin();
    let loud: Block = (0..frames)
        .map(|frame| [0.3 * tone(frame, 12_000.0) + body * tone(frame, 200.0); 2])
        .collect();
    let probe: Block = (0..frames)
        .map(|frame| [1e-4 * tone(frame, hz); 2])
        .collect();
    let [with, without] = [sum(&loud, &probe), loud].map(|block| deessed(&block, rate));
    let settled = rate as usize / 2..frames;
    let power = |frames: &[[f64; 2]]| frames.iter().map(|pair| pair[0] * pair[0]).sum::<f64>();
    let difference: Block = with
        .iter()
        .zip(&without)
        .map(|(a, b)| [a[0] - b[0], a[1] - b[1]])
        .collect();
    10.0 * (power(&difference[settled.clone()]) / power(&probe[settled])).log10()
}

#[test]
fn the_highs_only_ever_sink() {
    for rate in [44_100.0, 48_000.0] {
        for body in [0.0, 0.45] {
            for hz in (3_000..=10_000).step_by(250).map(f64::from) {
                let change = response(hz, body, rate);
                assert!(change < 1e-6, "{rate} Hz, body {body}, {hz} Hz: +{change}");
            }
        }
        let full = response(8_000.0, 0.0, rate);
        let partial = response(8_000.0, 0.45, rate);
        assert!(
            full < -3.5 && (-3.0..-0.5).contains(&partial),
            "{full} {partial}"
        );
    }
}

#[test]
fn only_the_strong_filter_deesses() {
    assert_eq!(Spectral::Off.deesser(), None);
    assert_eq!(Spectral::Gentle.deesser(), None);
    assert!(Spectral::Strong.deesser().is_some());
}
