use super::*;
use crate::mastering::{tests::noise, Preset};
use std::{f64::consts::TAU, ops::Range};

mod master;
mod song;

const RATE: f64 = 44_100.0;
/// A hit every 250 ms.
const PERIOD: usize = RATE as usize / 4;

/// Hits of noise and a low tone that fade with 30 ms, over a bed of noise 46 dB lower, so that
/// the level never reaches silence.
pub(super) fn hits(seconds: f64) -> Block {
    let mut seed = 3;
    (0..(seconds * RATE) as usize)
        .map(|frame| {
            let since = (frame % PERIOD) as f64 / RATE;
            let fade = (-since / 0.03).exp();
            let hit = fade * (0.3 * noise(&mut seed) + 0.3 * (TAU * 60.0 * since).sin());
            let sample = hit + 0.005 * noise(&mut seed);
            [sample, 0.9 * sample]
        })
        .collect()
}

fn shaped(frames: &Block, amounts: Transients) -> Block {
    let mut shaped = frames.clone();
    Shaper::new(amounts, RATE).process(&mut shaped);
    shaped
}

/// Level in decibels of the frames from `milliseconds` after every hit, after the first second.
fn level(frames: &Block, milliseconds: Range<f64>) -> f64 {
    let frame = |ms: f64| (ms * RATE / 1000.0) as usize;
    let inside = frame(milliseconds.start)..frame(milliseconds.end);
    let power: f64 = frames
        .iter()
        .enumerate()
        .skip(RATE as usize)
        .filter(|(index, _)| inside.contains(&(index % PERIOD)))
        .map(|(_, pair)| pair[0] * pair[0] + pair[1] * pair[1])
        .sum();
    10.0 * power.log10()
}

/// How many decibels `amounts` change the start of the hits and their tail.
fn change(amounts: Transients) -> (f64, f64) {
    let original = hits(3.0);
    let shaped = shaped(&original, amounts);
    let difference = |range: Range<f64>| level(&shaped, range.clone()) - level(&original, range);
    (difference(2.0..15.0), difference(60.0..100.0))
}

fn amounts(attack: f64, sustain: f64) -> Transients {
    Transients { attack, sustain }
}

#[test]
fn attack_raises_or_lowers_the_hits_and_leaves_their_tail() {
    let (hit, tail) = change(amounts(6.0, 0.0));
    assert!(hit > 3.0, "{hit}");
    assert!(tail.abs() < 0.3, "{tail}");
    let (hit, tail) = change(amounts(-6.0, 0.0));
    assert!(hit < -3.0, "{hit}");
    assert!(tail.abs() < 0.3, "{tail}");
}

#[test]
fn sustain_raises_or_lowers_the_tail_and_leaves_the_hits() {
    let (hit, tail) = change(amounts(0.0, 6.0));
    assert!(tail > 2.0, "{tail}");
    assert!(hit.abs() < 0.3, "{hit}");
    let (hit, tail) = change(amounts(0.0, -6.0));
    assert!(tail < -2.0, "{tail}");
    assert!(hit.abs() < 0.3, "{hit}");
}

#[test]
fn the_level_of_a_sound_does_not_change_its_shape() {
    let original = hits(2.0);
    let amounts = amounts(4.0, -3.0);
    let loud = shaped(&original, amounts);
    for scale in [0.01, 0.3, 2.0] {
        let quieter: Block = original
            .iter()
            .map(|pair| pair.map(|s| s * scale))
            .collect();
        let largest = shaped(&quieter, amounts)
            .iter()
            .zip(&loud)
            .flat_map(|(a, b)| [0, 1].map(|side| (a[side] / scale - b[side]).abs()))
            .fold(0.0, f64::max);
        assert!(largest < 1e-9, "{scale}: {largest}");
    }
}

#[test]
fn steady_tones_stay_as_they_are() {
    for frequency in [50.0, 1_000.0] {
        let tone: Block = (0..RATE as usize)
            .map(|frame| [0.5 * (TAU * frequency * frame as f64 / RATE).sin(); 2])
            .collect();
        for amounts in [amounts(6.0, -6.0), amounts(-6.0, 6.0)] {
            let largest = shaped(&tone, amounts)
                .iter()
                .zip(&tone)
                .skip(RATE as usize / 5)
                .filter(|(_, before)| before[0].abs() > 0.01)
                .map(|(after, before)| (20.0 * (after[0] / before[0]).log10()).abs())
                .fold(0.0, f64::max);
            assert!(largest < 0.05, "{frequency} Hz, {amounts:?}: {largest} dB");
        }
    }
}

/// Bursts of noise 20 ms long every 125 ms, every second one 20 dB quieter, over a tone at
/// `background`, or over digital silence.
fn alternating(background: f64) -> Block {
    let mut seed = 9;
    (0..2 * RATE as usize)
        .map(|frame| {
            let (index, inside) = (frame / BEAT, frame % BEAT);
            let level = if index % 2 == 0 { 0.5 } else { 0.05 };
            let hit = if inside < BURST {
                level * noise(&mut seed)
            } else {
                0.0
            };
            let sample = hit + background * (TAU * 220.0 * frame as f64 / RATE).sin();
            [sample, sample]
        })
        .collect()
}

const BEAT: usize = RATE as usize / 8;
const BURST: usize = RATE as usize / 50;

/// How many decibels `amounts` change the first 2 to 15 ms of the loud and the quiet bursts.
fn burst_changes(original: &Block, amounts: Transients) -> [f64; 2] {
    let shaped = shaped(original, amounts);
    let inside = (2 * RATE as usize / 1000)..(15 * RATE as usize / 1000);
    [0, 1].map(|parity| {
        let power = |frames: &Block| {
            frames
                .iter()
                .enumerate()
                .skip(RATE as usize / 2)
                .filter(|(frame, _)| (frame / BEAT) % 2 == parity)
                .filter(|(frame, _)| inside.contains(&(frame % BEAT)))
                .map(|(_, pair)| pair[0] * pair[0])
                .sum::<f64>()
        };
        10.0 * (power(&shaped) / power(original)).log10()
    })
}

#[test]
fn a_quieter_hit_after_a_loud_one_gets_its_own_attack_whatever_the_sustain() {
    for background in [0.0, 0.005] {
        let original = alternating(background);
        for attack in [4.0, 0.0, -6.0] {
            let [loud, quiet] = burst_changes(&original, amounts(attack, 0.0));
            assert!((quiet - loud).abs() < 0.5, "{attack}: {loud} {quiet}");
            assert!((quiet - attack).abs() < 1.5, "{attack}: {quiet}");
            for sustain in [4.0, -6.0] {
                let [_, combined] = burst_changes(&original, amounts(attack, sustain));
                let shift = combined - quiet;
                assert!(
                    shift.abs() < 0.3,
                    "{background} {attack}/{sustain}: {shift}"
                );
            }
        }
    }
}

#[test]
fn a_hit_after_silence_starts_without_gain() {
    let original = alternating(0.0);
    for amounts in [amounts(4.0, -6.0), amounts(-6.0, 4.0)] {
        let shaped = shaped(&original, amounts);
        for start in (BEAT..original.len()).step_by(BEAT) {
            let first = (start..start + BURST)
                .find(|frame| original[*frame][0] != 0.0)
                .unwrap();
            let change = 20.0 * (shaped[first][0] / original[first][0]).log10();
            assert!(change.abs() < 0.2, "{amounts:?} at {start}: {change}");
        }
    }
}

/// The largest change of the gain within 3 ms, from 100 ms on, while `tone` follows 20 ms of a
/// hit that is 17 dB louder. The tone is a cosine of `frequency` with `ripple` decibels of 6 Hz
/// tremolo.
fn release_jump(rate: f64, frequency: f64, ripple: f64) -> f64 {
    let mut shaper = Shaper::new(amounts(0.0, -6.0), rate);
    let gains: Vec<f64> = (0..(2.0 * rate) as usize)
        .map(|frame| {
            let seconds = frame as f64 / rate;
            let level = if seconds < 0.02 {
                0.7
            } else {
                0.1 * amplitude(ripple * (TAU * 6.0 * seconds).sin())
            };
            shaper.next((level * (TAU * frequency * seconds).cos()).abs())
        })
        .collect();
    let window = (0.003 * rate) as usize;
    gains[(0.1 * rate) as usize..]
        .windows(window)
        .map(|gains| (gains[window - 1] - gains[0]).abs())
        .fold(0.0, f64::max)
}

#[test]
fn a_steady_tone_after_a_hit_releases_the_sustain_smoothly() {
    for rate in [44_100.0, 48_000.0] {
        let tones = [
            (220.0, 0.0),
            (1000.0, 0.0),
            (rate / 8.0 + 1.0, 0.0),
            (rate / 4.0 + 1.0, 0.0),
            (220.0, 0.2),
        ];
        for (frequency, ripple) in tones {
            let jump = release_jump(rate, frequency, ripple);
            assert!(jump < 0.5, "{rate}, {frequency} Hz, {ripple} dB: {jump}");
        }
    }
}

#[test]
fn silence_stays_silent_and_the_detector_comes_to_rest() {
    let mut frames = hits(0.25);
    frames.extend(vec![[0.0; 2]; 30 * RATE as usize]);
    frames.extend(vec![[1e-300, -1e-300]; RATE as usize]);
    let mut shaper = Shaper::new(amounts(6.0, 6.0), RATE);
    shaper.process(&mut frames);
    let quiet = &frames[PERIOD + RATE as usize..];
    assert!(frames.iter().flatten().all(|sample| sample.is_finite()));
    assert!(quiet[..RATE as usize].iter().flatten().all(|s| *s == 0.0));
    assert!(quiet.iter().flatten().all(|s| s.is_normal() || *s == 0.0));
    assert_eq!((shaper.onset, shaper.decay, shaper.gain), (0.0, 0.0, 0.0));
}

#[test]
fn neutral_amounts_add_no_stage() {
    assert!(Shaper::stage(Transients::NEUTRAL, RATE).is_none());
    assert!(Transients::default().is_neutral());
}

fn crest(crest: f64) -> Profile {
    Profile {
        loudness: Some(-14.0),
        usual_peak: -14.0 + crest,
        ..Profile::default()
    }
}

#[test]
fn presets_shape_only_songs_that_miss_their_target() {
    let song = |preset: Preset, value: f64| preset.target().impact.propose(&crest(value));
    assert!(song(Preset::Punchy, 12.0).attack > 0.0);
    assert!(song(Preset::Punchy, 15.0).is_neutral());
    assert!(song(Preset::Warm, 15.0).attack < 0.0);
    assert!(song(Preset::Warm, 12.0).is_neutral());
    for value in [6.0, 10.0, 16.0] {
        assert!(song(Preset::Balanced, value).is_neutral());
        assert!(song(Preset::Clear, value).is_neutral());
    }
    let silence = Profile::default();
    assert!(Preset::Punchy
        .target()
        .impact
        .propose(&silence)
        .is_neutral());
}

#[test]
fn drums_trade_attack_against_sustain() {
    use crate::mastering::track_plan::Role;
    let drums =
        |preset: Preset, value: f64| preset.track(Role::Drums).impact.propose(&crest(value));
    let punchy = drums(Preset::Punchy, 12.0);
    assert!(punchy.attack > 0.0 && punchy.sustain < 0.0, "{punchy:?}");
    assert!(drums(Preset::Punchy, 16.0).is_neutral());
    let warm = drums(Preset::Warm, 16.0);
    assert!(warm.attack < 0.0 && warm.sustain > 0.0, "{warm:?}");
    assert!(drums(Preset::Balanced, 12.0).is_neutral());
    for role in [Role::Vocals, Role::Bass, Role::Other] {
        assert!(Preset::Punchy
            .track(role)
            .impact
            .propose(&crest(4.0))
            .is_neutral());
    }
}
