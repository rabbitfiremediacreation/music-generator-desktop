//! Lowers the resonances of a track with the spectral filter from mastering.
use crate::{
    error::{Error, Result},
    mastering::{audio::Block, resonance::Resonance, Spectral},
    signal::fft::SIZE,
    stems::{model::RATE, spectral::repair::edge_weight},
};
use std::ops::Range;
use tokio_util::sync::CancellationToken;

/// Filter the range in place. The filter hears the audio before it and silence behind the end.
pub(super) fn lower(
    audio: &mut [[f32; 2]],
    range: Range<usize>,
    strength: Spectral,
    cancel: &CancellationToken,
) -> Result<()> {
    let Some(mut filter) = Resonance::stage(strength.settings(), f64::from(RATE)) else {
        return Ok(());
    };
    let latency = filter.latency();
    let mut block = Block::new();
    for start in (range.start.saturating_sub(SIZE)..range.end + latency).step_by(SIZE) {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        block.clear();
        block.extend((start..start + SIZE).map(|frame| {
            audio
                .get(frame)
                .map_or([0.0; 2], |pair| pair.map(f64::from))
        }));
        filter.process(&mut block);
        for (wet, time) in block.iter().zip(start..) {
            let frame = time.wrapping_sub(latency);
            if range.contains(&frame) {
                let weight = edge_weight(frame - range.start, range.len());
                for (sample, wet) in audio[frame].iter_mut().zip(wet) {
                    let dry = f64::from(*sample);
                    *sample = (dry + (wet - dry) * weight) as f32;
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    const RINGING: f64 = 6_200.0;
    const MELODY: f64 = 440.0;

    fn tone(hz: f64, frame: usize) -> f64 {
        (TAU * hz * frame as f64 / f64::from(RATE)).sin()
    }

    /// Steady noise with a melody and a ringing tone.
    fn track(frames: usize) -> Vec<[f32; 2]> {
        let mut seed = 7_u32;
        (0..frames)
            .map(|frame| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let noise = f64::from(seed) / f64::from(u32::MAX) - 0.5;
                let sample = 0.1 * noise + 0.1 * (tone(RINGING, frame) + tone(MELODY, frame));
                [sample as f32, -sample as f32]
            })
            .collect()
    }

    fn level(audio: &[[f32; 2]], range: Range<usize>, hz: f64) -> f64 {
        range
            .map(|frame| f64::from(audio[frame][0]) * tone(hz, frame))
            .sum()
    }

    #[test]
    fn lowers_a_ringing_tone_inside_the_range_and_keeps_the_rest() {
        let rate = RATE as usize;
        let range = rate / 2..rate * 2;
        let dry = track(rate * 2);
        let mut kept = 1.0;
        for strength in [Spectral::Gentle, Spectral::Strong] {
            let mut wet = dry.clone();
            lower(&mut wet, range.clone(), strength, &CancellationToken::new()).unwrap();
            assert_eq!(wet[..range.start], dry[..range.start]);
            let change = |hz| level(&wet, rate..range.end, hz) / level(&dry, rate..range.end, hz);
            assert!(change(RINGING) < kept - 0.15, "{}", change(RINGING));
            assert!((change(MELODY) - 1.0).abs() < 0.04, "{}", change(MELODY));
            kept = change(RINGING);
        }
    }
}
