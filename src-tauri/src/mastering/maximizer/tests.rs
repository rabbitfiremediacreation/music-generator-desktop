use super::*;
use crate::mastering::audio::Block;
use std::f64::consts::TAU;

const RATE: f64 = 44_100.0;
const LOUDER: [Maximizer; 3] = [Maximizer::Adaptive, Maximizer::Clip, Maximizer::Bands];

/// Send frames through the stages at a ceiling of one and remove their delay.
fn maximize(maximizer: Maximizer, frames: &Block) -> Block {
    let mut frames = frames.clone();
    let mut stages = maximizer.stages(1.0, 1.0, RATE);
    let latency = stages.iter().map(|stage| stage.latency()).sum();
    frames.extend(vec![[0.0; 2]; latency]);
    stages
        .iter_mut()
        .for_each(|stage| stage.process(&mut frames));
    frames.split_off(latency)
}

fn tone(seconds: f64, frequency: f64, level: f64) -> impl Iterator<Item = f64> {
    (0..(seconds * RATE) as usize)
        .map(move |frame| level * (TAU * frequency * frame as f64 / RATE).sin())
}

/// How much of one frequency is left in the first channel, as an amplitude.
fn level(frames: &[[f64; 2]], frequency: f64) -> f64 {
    let (real, imaginary) =
        frames
            .iter()
            .enumerate()
            .fold((0.0, 0.0), |(real, imaginary), (frame, pair)| {
                let angle = TAU * frequency * frame as f64 / RATE;
                (
                    real + pair[0] * angle.cos(),
                    imaginary + pair[0] * angle.sin(),
                )
            });
    2.0 * real.hypot(imaginary) / frames.len() as f64
}

#[test]
fn quiet_music_passes_unchanged() {
    let quiet: Block = tone(0.5, 60.0, 0.3)
        .zip(tone(0.5, 5_000.0, 0.2))
        .map(|(low, high)| [low + high, low - high])
        .collect();
    for maximizer in LOUDER {
        for (before, after) in quiet.iter().zip(maximize(maximizer, &quiet)) {
            assert!((before[0] - after[0]).abs() < 1e-9, "{maximizer:?}");
            assert!((before[1] - after[1]).abs() < 1e-9, "{maximizer:?}");
        }
    }
}

#[test]
fn bands_leave_the_highs_alone_while_the_bass_is_lowered() {
    let frames: Block = tone(1.0, 60.0, 1.6)
        .zip(tone(1.0, 8_000.0, 0.2))
        .map(|(low, high)| [low + high; 2])
        .collect();
    let left = |maximizer| {
        let after = maximize(maximizer, &frames);
        let middle = &after[RATE as usize / 4..][..RATE as usize / 2];
        (level(middle, 60.0) / 1.6, level(middle, 8_000.0) / 0.2)
    };
    let (low, high) = left(Maximizer::Bands);
    assert!(low < 0.75, "{low}");
    assert!(high > 0.9, "{high}");
    let (_, high) = left(Maximizer::Adaptive);
    assert!(high < 0.75, "{high}");
}

#[test]
fn a_single_hit_hardly_lowers_what_follows() {
    let hit = RATE as usize / 2;
    let mut frames: Block = tone(1.0, 440.0, 0.5).map(|sample| [sample; 2]).collect();
    for (frame, pair) in frames[hit..][..40].iter_mut().enumerate() {
        *pair = [pair[0] + (1.2 * (TAU * frame as f64 / 40.0).sin()); 2];
    }
    let after_hit = |maximizer| {
        let after = maximize(maximizer, &frames);
        let range = hit + RATE as usize / 50..hit + RATE as usize / 10;
        let energy = |frames: &[[f64; 2]]| frames.iter().map(|pair| pair[0] * pair[0]).sum::<f64>();
        (energy(&after[range.clone()]) / energy(&frames[range])).sqrt()
    };
    let steady = after_hit(Maximizer::Off);
    for maximizer in LOUDER {
        let left = after_hit(maximizer);
        assert!(
            left > steady + 0.03,
            "{maximizer:?}: {left}, steady {steady}"
        );
    }
    assert!(after_hit(Maximizer::Clip) > 0.98);
}

#[test]
fn the_parts_of_a_peak_pay_for_it_together() {
    for parts in [[1.2, 0.3, -0.1], [-0.7, -0.7, 0.0], [0.0, 0.0, 1.5]] {
        let gains = bands::shares(parts, 1.0);
        let sum: f64 = parts
            .iter()
            .zip(gains)
            .map(|(part, gain)| part * gain)
            .sum();
        assert!((sum.abs() - 1.0).abs() < 1e-9, "{parts:?}: {sum}");
    }
}
