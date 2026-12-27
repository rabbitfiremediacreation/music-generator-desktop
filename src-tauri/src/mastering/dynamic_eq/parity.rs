//! The live preview computes the same bands in `frontend/mastering/live/channel.ts`. Both sides
//! render the same signal and compare it with the same values.
use super::DynamicEqBands;
use crate::mastering::{audio::Block, chain::Chain};
use serde::Deserialize;
use std::{collections::BTreeMap, f64::consts::TAU};

const RATE: f64 = 48_000.0;
const FRAMES: usize = 9_600;

#[derive(Deserialize)]
struct Reference {
    loudness: f64,
    bands: DynamicEqBands,
    samples: BTreeMap<usize, [f64; 2]>,
}

#[test]
fn the_master_matches_the_live_preview() {
    let expected: Reference = serde_json::from_str(include_str!(
        "../../../../frontend/mastering/live/dynamic-eq-parity.json"
    ))
    .unwrap();
    let mut sound: Block = (0..FRAMES)
        .map(|frame| {
            let sine = |hz: f64| (TAU * hz * frame as f64 / RATE).sin();
            let loud = if frame > FRAMES / 2 { 0.4 } else { 0.02 };
            [
                0.2 * sine(220.0) + loud * sine(3_000.0),
                0.1 * sine(220.0) + loud * sine(2_500.0),
            ]
        })
        .collect();
    let stage = expected.bands.stage(Some(expected.loudness), RATE);
    Chain::new(stage.into_iter().collect()).process(&mut sound);
    for (frame, values) in expected.samples {
        for (sample, value) in sound[frame].iter().zip(values) {
            assert!((sample - value).abs() < 1e-7, "{frame}: {:?}", sound[frame]);
        }
    }
}
