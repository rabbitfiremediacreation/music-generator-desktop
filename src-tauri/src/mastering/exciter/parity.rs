//! The live preview adds the same harmonics in `frontend/mastering/live/exciter.ts`. Both sides
//! render the same signal and compare it with the same values.
use super::Exciter;
use crate::mastering::{audio::Block, chain::Chain};
use serde::Deserialize;
use std::{collections::BTreeMap, f64::consts::TAU};

const RATE: f64 = 48_000.0;
const FRAMES: usize = 9_600;

#[derive(Deserialize)]
struct Reference {
    gain: f64,
    samples: BTreeMap<usize, [f64; 2]>,
}

#[test]
fn the_master_matches_the_live_preview() {
    let expected: Reference = serde_json::from_str(include_str!(
        "../../../../frontend/mastering/live/exciter-parity.json"
    ))
    .unwrap();
    let mut sound: Block = (0..FRAMES)
        .map(|frame| {
            let sine = |hz: f64| (TAU * hz * frame as f64 / RATE).sin();
            let loud = if frame > FRAMES / 2 { 0.4 } else { 0.02 };
            [
                0.2 * sine(220.0) + loud * sine(3_000.0),
                0.1 * sine(220.0) + loud * sine(4_100.0),
            ]
        })
        .collect();
    let mut chain = Chain::new(Exciter::stage(expected.gain, RATE).into_iter().collect());
    sound.resize(FRAMES + chain.latency(), [0.0; 2]);
    chain.process(&mut sound);
    assert_eq!(sound.len(), FRAMES);
    for (frame, values) in expected.samples {
        for (sample, value) in sound[frame].iter().zip(values) {
            assert!((sample - value).abs() < 3e-6, "{frame}: {:?}", sound[frame]);
        }
    }
}
