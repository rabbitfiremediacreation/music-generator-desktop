use super::*;
use crate::analysis_format::engine_input;

/// Half a second of a tone whose second channel sounds an octave higher.
fn tone(rate: u16, channels: u16) -> Vec<i16> {
    (0..rate / 2)
        .flat_map(|frame| (1..=channels).map(move |channel| (frame, channel)))
        .map(|(frame, channel)| {
            let turns = 440.0 * f64::from(channel) * f64::from(frame) / f64::from(rate);
            (12_000.0 * (turns * std::f64::consts::TAU).sin()) as i16
        })
        .collect()
}

fn chunk(id: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let mut chunk = id.to_vec();
    chunk.extend((body.len() as u32).to_be_bytes());
    chunk.extend(body);
    chunk.resize(chunk.len().next_multiple_of(2), 0);
    chunk
}

/// Build an AIFF file, or an AIFC file if a compression type is given.
fn aiff(
    compression: Option<&[u8; 4]>,
    rate: u16,
    channels: u16,
    bits: u16,
    sound: &[u8],
) -> Vec<u8> {
    let frames = sound.len() / usize::from(channels * bits / 8);
    let mut common = channels.to_be_bytes().to_vec();
    common.extend((frames as u32).to_be_bytes());
    common.extend(bits.to_be_bytes());
    common.extend(extended(rate));
    if let Some(compression) = compression {
        common.extend(compression);
        common.extend([0, 0]);
    }
    let form = if compression.is_some() {
        b"AIFC"
    } else {
        b"AIFF"
    };
    let body = [
        form.to_vec(),
        chunk(b"COMM", &common),
        chunk(b"FLLR", &[0; 33]),
        chunk(b"SSND", &[&[0; 8], sound].concat()),
    ]
    .concat();
    chunk(b"FORM", &body)
}

/// The 80-bit float AIFF stores a sample rate in, for rates from 32,768 Hz.
fn extended(rate: u16) -> [u8; 10] {
    assert!(rate >= 0x8000);
    let mut bytes = [0; 10];
    bytes[..2].copy_from_slice(&0x400E_u16.to_be_bytes());
    bytes[2..4].copy_from_slice(&rate.to_be_bytes());
    bytes
}

fn big_endian_16(samples: &[i16]) -> Vec<u8> {
    samples.iter().flat_map(|s| s.to_be_bytes()).collect()
}

fn big_endian_24(samples: &[i16]) -> Vec<u8> {
    let bytes = |s: &i16| [s.to_be_bytes()[0], s.to_be_bytes()[1], 0];
    samples.iter().flat_map(bytes).collect()
}

fn little_endian_16(samples: &[i16]) -> Vec<u8> {
    samples.iter().flat_map(|s| s.to_le_bytes()).collect()
}

#[test]
fn uncompressed_files_keep_rate_channels_and_samples() {
    type Encode = fn(&[i16]) -> Vec<u8>;
    let encodings: [(Option<&[u8; 4]>, u16, Encode); 6] = [
        (None, 16, big_endian_16),
        (None, 24, big_endian_24),
        (Some(b"NONE"), 16, big_endian_16),
        (Some(b"twos"), 16, big_endian_16),
        (Some(b"in24"), 24, big_endian_24),
        (Some(b"sowt"), 16, little_endian_16),
    ];
    for (compression, bits, encode) in encodings {
        for (rate, channels) in [(44_100, 1), (44_100, 2), (48_000, 1), (48_000, 2)] {
            let samples = tone(rate, channels);
            let data = aiff(compression, rate, channels, bits, &encode(&samples));
            assert!(is_container(&data));
            let wav = to_wav(data).unwrap();
            let facts = wav_facts(&wav).unwrap();
            assert_eq!(facts.sample_rate_hz, u32::from(rate));
            assert_eq!(facts.channels, u32::from(channels));
            assert_eq!(facts.bits_per_sample, 16);
            assert!(
                wav[HEADER_BYTES..] == little_endian_16(&samples),
                "{compression:?}, {bits} bit, {rate} Hz, {channels} channels"
            );
        }
    }
}

#[test]
fn the_content_decides_whatever_the_file_is_called() {
    let data = aiff(None, 44_100, 1, 16, &big_endian_16(&tone(44_100, 1)));
    for name in ["Mix.aif", "Mix.AIFF", "Mix.wav", "Mix.mp3"] {
        let (sent, filename) = engine_input(data.clone(), name.into()).unwrap();
        assert!(sent.starts_with(b"RIFF"), "{name}");
        assert_eq!(filename, "Mix.wav");
    }
}

#[test]
fn compressed_files_are_unsupported() {
    let data = aiff(Some(b"ima4"), 44_100, 2, 16, &[0; 68]);
    assert_eq!(code(to_wav(data)), "audio_analysis_type");
}

#[test]
fn truncated_and_empty_files_are_unreadable() {
    let whole = aiff(None, 44_100, 2, 16, &big_endian_16(&tone(44_100, 2)));
    for length in [12, 30, whole.len() / 2, whole.len() - 1] {
        let error = code(to_wav(whole[..length].to_vec()));
        assert_eq!(error, "audio_read", "{length} bytes");
    }
    let silent = aiff(None, 44_100, 2, 16, &[]);
    assert_eq!(code(to_wav(silent)), "audio_read");
}
