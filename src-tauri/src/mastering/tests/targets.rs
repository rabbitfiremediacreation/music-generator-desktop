//! Loudness targets on synthetic songs: reached, below their peak limit and honest about limiting.
use super::{music, write, Studio, MAXIMIZERS, RATE};
use crate::{
    mastering::{audio::Block, LoudnessTarget, Maximizer, Options, Way},
    stems::wave::WaveFormat,
};
use std::f64::consts::TAU;

const TARGETS: [LoudnessTarget; 3] = [
    LoudnessTarget::Streaming,
    LoudnessTarget::Apple,
    LoudnessTarget::Loud,
];

fn master(studio: &Studio, maximizer: Maximizer, loudness: LoudnessTarget) -> super::Outcome {
    let options = Options {
        maximizer,
        loudness,
        ..Options::default()
    };
    studio.master(options).0.outcome(options, Way::Stereo)
}

#[test]
fn every_target_is_reached_below_its_peak_limit() {
    let studio = Studio::new();
    write(
        &studio.source(),
        WaveFormat::Pcm24,
        RATE,
        2,
        &music(2.0, RATE, 0.3, 0.3),
    );
    let cases = TARGETS
        .map(|target| (Maximizer::Adaptive, target))
        .into_iter()
        .chain(MAXIMIZERS.map(|maximizer| (maximizer, LoudnessTarget::Loud)));
    for (maximizer, target) in cases {
        let outcome = master(&studio, maximizer, target);
        let level = target.level().unwrap();
        let loudness = outcome.loudness_after.unwrap();
        let case = format!("{maximizer:?} {target:?}: {outcome:?}");
        assert!((loudness - level.loudness).abs() <= 0.5, "{case}");
        assert!(outcome.true_peak.unwrap() <= level.peak, "{case}");
        assert_eq!(outcome.reached, Some(true), "{case}");
    }
}

/// A quiet tone with loud clicks, so that every decibel of loudness costs a decibel of limiting.
fn clicks(seconds: f64, click: f64) -> Block {
    let rate = f64::from(RATE);
    (0..(seconds * rate) as usize)
        .map(|frame| {
            let time = frame as f64 / rate;
            let hit = if (time * 8.0).fract() * rate / 8.0 < 4.0 {
                click
            } else {
                0.0
            };
            [0.03 * (TAU * 220.0 * time).sin() + hit; 2]
        })
        .collect()
}

#[test]
fn deep_limiting_is_reported_instead_of_hidden() {
    let studio = Studio::new();
    write(
        &studio.source(),
        WaveFormat::Pcm24,
        RATE,
        2,
        &music(2.0, RATE, 0.3, 0.3),
    );
    let gentle = master(&studio, Maximizer::Adaptive, LoudnessTarget::Streaming);
    assert!(!gentle.audible, "{gentle:?}");
    for (click, reached) in [(0.08, true), (0.9, false)] {
        write(
            &studio.source(),
            WaveFormat::Pcm24,
            RATE,
            2,
            &clicks(2.0, click),
        );
        let loud = master(&studio, Maximizer::Adaptive, LoudnessTarget::Loud);
        assert!(loud.audible, "{click}: {loud:?}");
        assert!(loud.limiting.unwrap() > 8.0, "{click}: {loud:?}");
        assert_eq!(loud.reached, Some(reached), "{click}: {loud:?}");
        assert!(loud.true_peak.unwrap() <= -2.0, "{click}: {loud:?}");
    }
}

#[test]
fn the_preset_loudness_has_no_target_and_silence_stays_silent() {
    let studio = Studio::new();
    write(
        &studio.source(),
        WaveFormat::Pcm24,
        RATE,
        2,
        &music(1.0, RATE, 0.3, 0.3),
    );
    let preset = master(&studio, Maximizer::Clip, LoudnessTarget::Preset);
    assert_eq!(preset.reached, None);
    assert!(preset.limiting.is_some() && preset.true_peak.unwrap() <= -1.0);
    write(
        &studio.source(),
        WaveFormat::Pcm24,
        RATE,
        2,
        &vec![[0.0; 2]; RATE as usize],
    );
    let silence = master(&studio, Maximizer::Bands, LoudnessTarget::Loud);
    assert_eq!(
        (silence.loudness_after, silence.reached),
        (None, Some(true))
    );
}
