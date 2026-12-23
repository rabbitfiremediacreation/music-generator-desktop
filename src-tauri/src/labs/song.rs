//! The audio file of a Labs engine: stereo float audio at 48 kHz.
use super::call::read_within;
use crate::audio_facts;
use std::{io::Cursor, ops::RangeInclusive, path::Path};

const SAMPLE_RATE: u32 = 48_000;
const CHANNELS: u32 = 2;
const FRAME_BYTES: u64 = 8;
/// Room for everything around the samples.
const MAX_HEADER_BYTES: u64 = 4_096;

/// Read a song of an accepted length, or nothing if the engine wrote anything else.
pub(super) async fn read(file: &Path, seconds: RangeInclusive<u32>) -> Option<Vec<u8>> {
    let frames = |seconds: u32| u64::from(seconds) * u64::from(SAMPLE_RATE);
    let accepted = frames(*seconds.start())..=frames(*seconds.end());
    let limit = accepted.end() * FRAME_BYTES + MAX_HEADER_BYTES;
    let audio = read_within(file, limit).await.ok()??;
    is_complete(&audio, accepted).then_some(audio)
}

fn is_complete(audio: &[u8], accepted: RangeInclusive<u64>) -> bool {
    let Ok((facts, start)) = audio_facts::float_data(&mut Cursor::new(audio)) else {
        return false;
    };
    if (facts.channels, facts.sample_rate_hz) != (CHANNELS, SAMPLE_RATE)
        || !accepted.contains(&facts.frames)
    {
        return false;
    }
    let samples = &audio[start as usize..][..(facts.frames * FRAME_BYTES) as usize];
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
    fn only_finite_stereo_float_audio_of_an_accepted_length_counts() {
        let samples = [0.5f32, -0.5, 0.25, -0.25];
        for accepted in [2..=2, 0..=2, 2..=3] {
            assert!(is_complete(&wav(3, 2, SAMPLE_RATE, &samples), accepted));
        }
        assert!(!is_complete(&wav(3, 2, SAMPLE_RATE, &samples), 3..=3));
        assert!(!is_complete(&wav(3, 2, SAMPLE_RATE, &samples), 0..=1));
        assert!(!is_complete(&wav(3, 1, SAMPLE_RATE, &samples), 4..=4));
        assert!(!is_complete(&wav(3, 2, 44_100, &samples), 2..=2));
        assert!(!is_complete(&wav(1, 2, SAMPLE_RATE, &samples), 2..=2));
        for broken in [f32::NAN, f32::INFINITY] {
            assert!(!is_complete(
                &wav(3, 2, SAMPLE_RATE, &[0.0, 0.0, 0.0, broken]),
                2..=2
            ));
        }
        assert!(!is_complete(b"RIFF", 2..=2));
    }
}
