use super::*;
use crate::audio_facts::{pcm16_data, wav_facts};

mod aiff;

const FLAC: &[u8] = include_bytes!("../../../tests/fixtures/analysis/tone.flac");
const AAC: &[u8] = include_bytes!("../../../tests/fixtures/analysis/tone-aac.m4a");
const ALAC: &[u8] = include_bytes!("../../../tests/fixtures/analysis/tone-alac.m4a");
const VORBIS: &[u8] = include_bytes!("../../../tests/fixtures/analysis/tone-vorbis.ogg");
const OPUS: &[u8] = include_bytes!("../../../tests/fixtures/analysis/tone-opus.ogg");

fn code(result: Result<Vec<u8>>) -> String {
    result.unwrap_err().to_string()
}

/// First-channel samples after the WAV header.
fn first_channel(wav: &[u8], channels: usize) -> Vec<i16> {
    wav[HEADER_BYTES..]
        .chunks_exact(channels * SAMPLE_BYTES)
        .map(|frame| i16::from_le_bytes([frame[0], frame[1]]))
        .collect()
}

#[test]
fn every_format_becomes_a_wav_of_the_same_tone() {
    for (name, data, channels) in [
        ("flac", FLAC, 2),
        ("aac", AAC, 1),
        ("alac", ALAC, 2),
        ("vorbis", VORBIS, 2),
    ] {
        assert!(is_container(data), "{name}");
        let wav = to_wav(data.to_vec()).unwrap();
        let facts = wav_facts(&wav).unwrap();
        assert_eq!(facts.sample_rate_hz, 44_100, "{name}");
        assert_eq!(facts.channels, channels, "{name}");
        assert_eq!(facts.bits_per_sample, 16, "{name}");
        assert!(
            (facts.duration_seconds - 0.5).abs() < 0.05,
            "{name}: {}",
            facts.duration_seconds
        );
        let samples = first_channel(&wav, channels as usize);
        let middle = &samples[samples.len() / 4..samples.len() * 3 / 4];
        let crossings = middle
            .windows(2)
            .filter(|pair| (pair[0] < 0) != (pair[1] < 0))
            .count();
        let hertz = crossings as f64 * 44_100.0 / 2.0 / middle.len() as f64;
        assert!((hertz - 440.0).abs() < 10.0, "{name}: {hertz} Hz");
    }
}

#[test]
fn lossless_formats_decode_to_identical_samples() {
    let flac = to_wav(FLAC.to_vec()).unwrap();
    let alac = to_wav(ALAC.to_vec()).unwrap();
    assert_eq!(flac, alac);
    assert!(pcm16_data(&mut Cursor::new(&flac)).is_ok());
}

#[test]
fn codecs_without_a_decoder_are_unsupported() {
    assert!(is_container(OPUS));
    assert_eq!(code(to_wav(OPUS.to_vec())), "audio_analysis_type");
}

#[test]
fn incomplete_files_are_unreadable() {
    for (name, data) in [
        ("flac", FLAC),
        ("aac", AAC),
        ("alac", ALAC),
        ("vorbis", VORBIS),
    ] {
        assert_eq!(
            code(to_wav(data[..data.len() / 2].to_vec())),
            "audio_read",
            "{name}"
        );
    }
}

#[test]
fn decoded_audio_stays_within_the_memory_limit() {
    let pcm_bytes = to_wav(FLAC.to_vec()).unwrap().len() - HEADER_BYTES;
    assert!(to_wav_within(FLAC.to_vec(), pcm_bytes).is_ok());
    assert_eq!(
        code(to_wav_within(FLAC.to_vec(), pcm_bytes - 1)),
        "audio_analysis_length"
    );
}
