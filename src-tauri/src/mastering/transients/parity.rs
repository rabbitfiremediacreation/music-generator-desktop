//! The live preview shapes the same hits in `frontend/mastering/live/transients.ts`, behind the same
//! width. Both sides render the same signal and compare it with the same values.
use super::{Shaper, Transients};
use crate::mastering::{audio::Block, chain::Chain, profile::Profile, width::Width};
use serde::Deserialize;
use std::{collections::BTreeMap, f64::consts::TAU};

const RATE: f64 = 48_000.0;
const FRAMES: usize = 24_000;
/// A hit every 125 ms, every second one 14 dB quieter.
const PERIOD: usize = 6_000;

#[derive(Deserialize)]
struct Reference {
    width: f64,
    impact: Transients,
    samples: BTreeMap<usize, [f64; 2]>,
}

fn signal(frame: usize) -> [f64; 2] {
    let sine = |hz: f64| (TAU * hz * frame as f64 / RATE).sin();
    let fade = (-((frame % PERIOD) as f64) / 1_440.0).exp();
    let hit = if (frame / PERIOD).is_multiple_of(2) {
        0.5 * fade
    } else {
        0.1 * fade
    };
    [
        hit * sine(180.0) + 0.01 * sine(700.0),
        hit * sine(1_900.0) + 0.01 * sine(700.0),
    ]
}

#[test]
fn the_master_matches_the_live_preview() {
    let expected: Reference = serde_json::from_str(include_str!(
        "../../../../frontend/mastering/live/transients-parity.json"
    ))
    .unwrap();
    let narrow = Profile {
        widest: -30.0,
        ..Profile::default()
    };
    let stages = Width::stage(expected.width, &narrow, RATE)
        .into_iter()
        .chain(Shaper::stage(expected.impact, RATE));
    let mut sound: Block = (0..FRAMES).map(signal).collect();
    Chain::new(stages.collect()).process(&mut sound);
    for (frame, values) in expected.samples {
        for (sample, value) in sound[frame].iter().zip(values) {
            assert!((sample - value).abs() < 1e-7, "{frame}: {:?}", sound[frame]);
        }
    }
}
