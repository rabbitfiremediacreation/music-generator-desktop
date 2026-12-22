//! The audio file of the engine, which has to match its contract exactly.
use super::call::read_at_most;
use crate::audio_facts;
use std::{io::Cursor, path::Path};

const SAMPLE_RATE: u32 = 48_000;
const CHANNELS: u32 = 2;
const FRAME_BYTES: u64 = 8;
/// Room for everything around the samples.
const MAX_HEADER_BYTES: u64 = 4_096;

/// Read stereo float audio of exactly the requested length, or nothing if the engine wrote anything else.
pub(super) async fn read(file: &Path, seconds: u32) -> Option<Vec<u8>> {
    let frames = u64::from(seconds) * u64::from(SAMPLE_RATE);
    let limit = frames * FRAME_BYTES + MAX_HEADER_BYTES;
    let audio = read_at_most(file, limit).await.ok()?;
    is_complete(&audio, frames).then_some(audio)
}

fn is_complete(audio: &[u8], frames: u64) -> bool {
    let Ok((facts, start)) = audio_facts::float_data(&mut Cursor::new(audio)) else {
        return false;
    };
    if (facts.channels, facts.sample_rate_hz, facts.frames) != (CHANNELS, SAMPLE_RATE, frames) {
        return false;
    }
    let samples = &audio[start as usize..][..(frames * FRAME_BYTES) as usize];
    samples
        .as_chunks::<4>()
        .0
        .iter()
        .all(|sample| f32::from_le_bytes(*sample).is_finite())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(encoding: u16, channels: u16, rate: u32, samples: &[f32]) -> Vec<u8> {
        let data: Vec<u8> = samples
            .iter()
            .flat_map(|sample| sample.to_le_bytes())
            .collect();
        let mut wav = Vec::from(*b"RIFF");
        wav.extend((36 + data.len() as u32).to_le_bytes());
        wav.extend(b"WAVEfmt \x10\0\0\0");
        wav.extend(encoding.to_le_bytes());
        wav.extend(channels.to_le_bytes());
        wav.extend(rate.to_le_bytes());
        wav.extend((rate * u32::from(channels) * 4).to_le_bytes());
        wav.extend((channels * 4).to_le_bytes());
        wav.extend(32u16.to_le_bytes());
        wav.extend(b"data");
        wav.extend((data.len() as u32).to_le_bytes());
        wav.extend(data);
        wav
    }

    #[test]
    fn only_finite_stereo_float_audio_of_the_requested_length_counts() {
        let samples = [0.5f32, -0.5, 0.25, -0.25];
        assert!(is_complete(&wav(3, 2, SAMPLE_RATE, &samples), 2));
        assert!(!is_complete(&wav(3, 2, SAMPLE_RATE, &samples), 3));
        assert!(!is_complete(&wav(3, 2, SAMPLE_RATE, &samples), 1));
        assert!(!is_complete(&wav(3, 1, SAMPLE_RATE, &samples), 4));
        assert!(!is_complete(&wav(3, 2, 44_100, &samples), 2));
        assert!(!is_complete(&wav(1, 2, SAMPLE_RATE, &samples), 2));
        for broken in [f32::NAN, f32::INFINITY] {
            assert!(!is_complete(
                &wav(3, 2, SAMPLE_RATE, &[0.0, 0.0, 0.0, broken]),
                2
            ));
        }
        assert!(!is_complete(b"RIFF", 2));
    }
}
