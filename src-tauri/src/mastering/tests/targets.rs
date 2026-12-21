//! Loudness targets on synthetic songs: reached, below their peak limit and honest about limiting.
use super::{measure, music, read, separate, write, Studio, MAXIMIZERS, RATE};
use crate::{
    mastering::{
        audio::Block, store::Reach, LoudnessTarget, Maximizer, Mix, Options, Spectral, Way,
    },
    stems::wave::WaveFormat,
};
use std::{f64::consts::TAU, path::Path};

const TARGETS: [LoudnessTarget; 3] = [
    LoudnessTarget::Streaming,
    LoudnessTarget::Apple,
    LoudnessTarget::Loud,
];

fn options(maximizer: Maximizer, loudness: LoudnessTarget) -> Options {
    Options {
        maximizer,
        loudness,
        spectral: Spectral::Off,
        ..Options::default()
    }
}

/// Master the source and check the written file against the peak limit of the target.
fn master_with(studio: &Studio, tracks: Option<&Path>, options: Options) -> super::Outcome {
    let (measured, file) = studio.master_with(tracks, options);
    let outcome = measured.outcome(options, Way::Stereo);
    let limit = options.loudness.level().map_or(-1.0, |level| level.peak);
    let written = measure(&file, &studio.work).unwrap().true_peak;
    assert!(
        written <= limit,
        "{options:?}: written {written}, {outcome:?}"
    );
    assert!(outcome.true_peak.unwrap() <= limit, "{outcome:?}");
    outcome
}

fn master(studio: &Studio, maximizer: Maximizer, loudness: LoudnessTarget) -> super::Outcome {
    master_with(studio, None, options(maximizer, loudness))
}

fn assert_reached(outcome: &super::Outcome) {
    let target = outcome.options.loudness.level().unwrap().loudness;
    let loudness = outcome.loudness_after.unwrap();
    assert!((loudness - target).abs() <= 0.5, "{outcome:?}");
    assert_eq!(outcome.reach, Some(Reach::Reached), "{outcome:?}");
}

fn sine(frame: usize, rate: f64, level: f64) -> f64 {
    level * (TAU * 997.0 * frame as f64 / rate).sin()
}

#[test]
fn every_target_is_reached_below_its_peak_limit() {
    let studio = Studio::new();
    let song = music(2.0, RATE, 0.3, 0.3);
    write(&studio.source(), WaveFormat::Pcm24, RATE, 2, &song);
    let cases = TARGETS
        .map(|target| (Maximizer::Adaptive, target))
        .into_iter()
        .chain(MAXIMIZERS.map(|maximizer| (maximizer, LoudnessTarget::Loud)));
    for (maximizer, target) in cases {
        assert_reached(&master(&studio, maximizer, target));
    }
}

/// A sine far below the gate of everything else and one impulse: the limiter holds the impulse
/// down over a long stretch of gain before the sine carries the loudness.
#[test]
fn a_lone_impulse_over_a_quiet_tone_still_reaches_loud() {
    let studio = Studio::new();
    let mut song: Block = (0..2 * RATE as usize)
        .map(|frame| [sine(frame, f64::from(RATE), 0.001); 2])
        .collect();
    song[22_050] = [0.9; 2];
    write(&studio.source(), WaveFormat::Float32, RATE, 2, &song);
    for maximizer in [Maximizer::Adaptive, Maximizer::Clip] {
        let outcome = master(&studio, maximizer, LoudnessTarget::Loud);
        assert_reached(&outcome);
        assert!(
            outcome.audible && outcome.deepest.unwrap() > 15.0,
            "{outcome:?}"
        );
    }
}

/// The same tone with a loud stretch of 10 ms: a target the search must bracket for several tries.
#[test]
fn a_short_loud_stretch_over_a_quiet_tone_still_reaches_streaming() {
    let studio = Studio::new();
    let mut song: Block = (0..2 * RATE as usize)
        .map(|frame| [sine(frame, f64::from(RATE), 0.001); 2])
        .collect();
    for frame in &mut song[22_050..22_491] {
        *frame = frame.map(|sample| sample * 900.0);
    }
    write(&studio.source(), WaveFormat::Float32, RATE, 2, &song);
    for maximizer in [Maximizer::Adaptive, Maximizer::Clip] {
        assert_reached(&master(&studio, maximizer, LoudnessTarget::Streaming));
    }
}

/// Full-scale samples that alternate and turn over shortly before their end swing far above
/// themselves between the samples, more than the limiter sees at a low rate.
fn burst(rate: u32, seconds: f64, level: f64) -> Block {
    let mut frames: Block = (0..(seconds * f64::from(rate)) as usize)
        .map(|frame| [sine(frame, f64::from(rate), level); 2])
        .collect();
    frames[7_900..8_100].fill([0.0; 2]);
    for index in 0..64 {
        let turned = usize::from(index >= 64 - 15);
        let sign = if (index + turned) % 2 == 0 { 1.0 } else { -1.0 };
        frames[7_936 + index] = [sign; 2];
    }
    frames
}

#[test]
fn peaks_between_the_samples_stay_below_the_limit_in_the_written_file() {
    let studio = Studio::new();
    write(
        &studio.source(),
        WaveFormat::Pcm24,
        8_000,
        2,
        &burst(8_000, 2.0, 0.06),
    );
    for maximizer in MAXIMIZERS {
        let outcome = master(&studio, maximizer, LoudnessTarget::Loud);
        assert!(outcome.reach.is_some(), "{outcome:?}");
    }
    let quiet = burst(RATE, 3.0, 0.0);
    let song: Block = (0..3 * 48_000)
        .map(|frame| [sine(frame, 48_000.0, 0.06); 2])
        .collect();
    write(&studio.source(), WaveFormat::Float32, 48_000, 2, &song);
    let tracks = separate(&studio, "drums", &quiet);
    let louder_drums = Options {
        tracks: true,
        mix: Mix {
            drums: 3.0,
            ..Mix::default()
        },
        ..options(Maximizer::Adaptive, LoudnessTarget::Loud)
    };
    master_with(&studio, Some(&tracks), louder_drums);
}

/// The burst alone over a tone far below it: its peaks need the correction pass, and the search
/// must judge every try by the loudness that remains after it.
#[test]
fn the_search_counts_the_loudness_the_peak_correction_takes() {
    let studio = Studio::new();
    write(
        &studio.source(),
        WaveFormat::Pcm24,
        8_000,
        2,
        &burst(8_000, 2.0, 0.0001),
    );
    assert_reached(&master(&studio, Maximizer::Off, LoudnessTarget::Loud));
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
    let song = music(2.0, RATE, 0.3, 0.3);
    write(&studio.source(), WaveFormat::Pcm24, RATE, 2, &song);
    let gentle = master(&studio, Maximizer::Adaptive, LoudnessTarget::Streaming);
    assert!(!gentle.audible, "{gentle:?}");
    for (click, reach) in [(0.12, Reach::Reached), (0.9, Reach::Capped)] {
        write(
            &studio.source(),
            WaveFormat::Pcm24,
            RATE,
            2,
            &clicks(2.0, click),
        );
        let loud = master(&studio, Maximizer::Adaptive, LoudnessTarget::Loud);
        assert!(
            loud.audible && loud.limiting.unwrap() > 8.0,
            "{click}: {loud:?}"
        );
        assert_eq!(loud.reach, Some(reach), "{click}: {loud:?}");
    }
}

#[test]
fn the_preset_loudness_has_no_target_and_silence_stays_untouched() {
    let studio = Studio::new();
    write(
        &studio.source(),
        WaveFormat::Pcm24,
        RATE,
        2,
        &music(1.0, RATE, 0.3, 0.3),
    );
    let preset = master(&studio, Maximizer::Clip, LoudnessTarget::Preset);
    assert_eq!(preset.reach, None);
    assert!(preset.limiting.is_some() && preset.deepest.is_some());
    let silence = vec![[0.0; 2]; RATE as usize];
    write(&studio.source(), WaveFormat::Pcm24, RATE, 2, &silence);
    let options = options(Maximizer::Bands, LoudnessTarget::Loud);
    let (measured, file) = studio.master(options);
    let outcome = measured.outcome(options, Way::Stereo);
    assert_eq!(
        (outcome.loudness_after, outcome.reach),
        (None, Some(Reach::Missed))
    );
    assert!(read(&file).iter().flatten().all(|sample| *sample == 0.0));
}
