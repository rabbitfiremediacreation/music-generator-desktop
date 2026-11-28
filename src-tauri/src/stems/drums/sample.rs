use crate::error::{message, Result};
use std::io::Cursor;

const MAX_SECONDS: u32 = 20;

/// A decoded one-shot in its native rate, always held as stereo frames.
#[derive(Debug, PartialEq)]
pub(crate) struct Sample {
    pub rate: u32,
    pub frames: Vec<[f32; 2]>,
}

/// Decode a PCM or float WAV one-shot of at most twenty seconds.
pub(crate) fn decode(bytes: &[u8]) -> Result<Sample> {
    let invalid = || message("stem_drum_sample_invalid");
    let mut reader = hound::WavReader::new(Cursor::new(bytes)).map_err(|_| invalid())?;
    let spec = reader.spec();
    if !matches!(spec.channels, 1 | 2)
        || !(8_000..=192_000).contains(&spec.sample_rate)
        || reader.duration() == 0
        || reader.duration() > spec.sample_rate * MAX_SECONDS
    {
        return Err(invalid());
    }
    let values: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader
            .samples::<f32>()
            .collect::<std::result::Result<_, _>>(),
        hound::SampleFormat::Int => {
            let scale = 2f32.powi(i32::from(spec.bits_per_sample) - 1);
            reader
                .samples::<i32>()
                .map(|value| value.map(|value| value as f32 / scale))
                .collect::<std::result::Result<_, _>>()
        }
    }
    .map_err(|_| invalid())?;
    if !values.iter().all(|value| value.is_finite()) {
        return Err(invalid());
    }
    let frames = match spec.channels {
        1 => values.iter().map(|&value| [value, value]).collect(),
        _ => values.as_chunks::<2>().0.to_vec(),
    };
    Ok(Sample {
        rate: spec.sample_rate,
        frames,
    })
}

#[cfg(test)]
pub(crate) fn test_wav(rate: u32, channels: u16, values: &[i16]) -> Vec<u8> {
    let spec = hound::WavSpec {
        channels,
        sample_rate: rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut bytes = Cursor::new(Vec::new());
    let mut writer = hound::WavWriter::new(&mut bytes, spec).unwrap();
    for &value in values {
        writer.write_sample(value).unwrap();
    }
    writer.finalize().unwrap();
    bytes.into_inner()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mono_pcm_becomes_stereo_float() {
        let sample = decode(&test_wav(48_000, 1, &[16_384, -32_768])).unwrap();
        assert_eq!(sample.rate, 48_000);
        assert_eq!(sample.frames, vec![[0.5, 0.5], [-1.0, -1.0]]);
    }

    #[test]
    fn stereo_frames_keep_their_sides() {
        let sample = decode(&test_wav(44_100, 2, &[16_384, -16_384])).unwrap();
        assert_eq!(sample.frames, vec![[0.5, -0.5]]);
    }

    #[test]
    fn rejects_non_wave_and_empty_audio() {
        assert!(decode(b"not a wave").is_err());
        assert!(decode(&test_wav(44_100, 1, &[])).is_err());
    }

    #[test]
    fn bundled_samples_decode() {
        for kit in super::super::kit::builtin_kits() {
            for pad in kit.pads {
                let super::super::model::SampleRef::Builtin(name) = pad.sample else {
                    panic!("builtin kit uses builtin samples");
                };
                let bytes = super::super::kit::builtin_sample(&name).unwrap();
                assert_eq!(decode(bytes).unwrap().rate, 44_100);
            }
        }
    }
}
