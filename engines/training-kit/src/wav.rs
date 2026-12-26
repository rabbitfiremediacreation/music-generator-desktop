//! Recordings as the app hands them over: WAV files with 48 kHz.

use anyhow::{bail, ensure, Context, Result};
use std::path::Path;

/// Samples per second of the model.
pub const RATE: usize = 48_000;
const PCM: u16 = 1;
const FLOAT: u16 = 3;
/// The real format then stands further back in the header.
const EXTENSIBLE: u16 = 0xfffe;

/// Left and right channel of equal length.
#[derive(Debug)]
pub struct Stereo(pub [Vec<f32>; 2]);

impl Stereo {
    /// Samples per channel.
    pub fn frames(&self) -> usize {
        self.0[0].len()
    }
}

struct Format {
    kind: u16,
    channels: usize,
    rate: u32,
    bytes: usize,
}

fn number<const N: usize>(bytes: &[u8], start: usize) -> Result<[u8; N]> {
    let part = bytes.get(start..start + N);
    Ok(part.context("The WAV header is incomplete")?.try_into()?)
}

impl Format {
    fn read(chunk: &[u8]) -> Result<Self> {
        let short = |start| number(chunk, start).map(u16::from_le_bytes);
        let kind = match short(0)? {
            EXTENSIBLE => short(24)?,
            kind => kind,
        };
        Ok(Self {
            kind,
            channels: short(2)?.into(),
            rate: u32::from_le_bytes(number(chunk, 4)?),
            bytes: usize::from(short(14)?) / 8,
        })
    }

    /// Reads one sample of this format.
    fn sample(&self) -> Result<fn(&[u8]) -> f32> {
        Ok(match (self.kind, self.bytes) {
            (PCM, 2) => |x| f32::from(i16::from_le_bytes([x[0], x[1]])) / 32_768.0,
            (PCM, 3) => |x| (i32::from_le_bytes([0, x[0], x[1], x[2]]) >> 8) as f32 / 8_388_608.0,
            (PCM, 4) => |x| i32::from_le_bytes([x[0], x[1], x[2], x[3]]) as f32 / 2_147_483_648.0,
            (FLOAT, 4) => |x| f32::from_le_bytes([x[0], x[1], x[2], x[3]]),
            _ => bail!("Unsupported WAV format"),
        })
    }
}

/// The named chunks behind the RIFF header. A length past the end means up to the end.
fn chunks(bytes: &[u8]) -> impl Iterator<Item = (&[u8], &[u8])> {
    let mut rest = bytes.get(12..).unwrap_or_default();
    std::iter::from_fn(move || {
        let (name, after) = rest.split_at_checked(4)?;
        let (length, after) = after.split_at_checked(4)?;
        let length = u32::from_le_bytes(length.try_into().ok()?) as usize;
        let (body, after) = after.split_at(length.min(after.len()));
        rest = after.get(length % 2..).unwrap_or_default();
        Some((name, body))
    })
}

fn decode(bytes: &[u8]) -> Result<Stereo> {
    ensure!(
        bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WAVE"),
        "The recording is not a WAV file"
    );
    let chunk = |wanted: &[u8]| {
        chunks(bytes)
            .find(|(name, _)| *name == wanted)
            .map(|(_, body)| body)
            .context("The WAV file is incomplete")
    };
    let format = Format::read(chunk(b"fmt ")?)?;
    ensure!(
        format.rate as usize == RATE && [1, 2].contains(&format.channels),
        "The recording must have 48 kHz and one or two channels"
    );
    let sample = format.sample()?;
    let frames = chunk(b"data")?.chunks_exact(format.channels * format.bytes);
    let channel = |index: usize| -> Vec<f32> {
        let start = index.min(format.channels - 1) * format.bytes;
        let samples = frames.clone().map(|frame| sample(&frame[start..]));
        samples.collect()
    };
    let stereo = Stereo([channel(0), channel(1)]);
    ensure!(!stereo.0[0].is_empty(), "The recording is empty");
    ensure!(
        stereo.0.iter().flatten().all(|sample| sample.is_finite()),
        "The recording has damaged samples"
    );
    Ok(stereo)
}

pub fn read(path: &Path) -> Result<Stereo> {
    decode(&std::fs::read(path)?).with_context(|| format!("Could not read {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(kind: u16, channels: u16, rate: u32, bits: u16, data: &[u8]) -> Vec<u8> {
        let mut format = [kind.to_le_bytes(), channels.to_le_bytes()].concat();
        format.extend(rate.to_le_bytes());
        format.extend([0; 6]);
        format.extend(bits.to_le_bytes());
        let chunk =
            |name: &[u8], body: &[u8]| [name, &(body.len() as u32).to_le_bytes(), body].concat();
        [
            &b"RIFF\0\0\0\0WAVE"[..],
            &chunk(b"LIST", b"abc"),
            b"\0",
            &chunk(b"fmt ", &format),
            &chunk(b"data", data),
        ]
        .concat()
    }

    #[test]
    fn reads_integers_and_floats_in_one_or_two_channels() {
        let stereo = decode(&file(PCM, 2, 48_000, 16, &[0, 64, 0, 192, 0, 0, 0, 128])).unwrap();
        assert_eq!(stereo.0, [[0.5, 0.0], [-0.5, -1.0]]);
        let mono = decode(&file(PCM, 1, 48_000, 24, &[0, 0, 192])).unwrap();
        assert_eq!(mono.0, [[-0.5], [-0.5]]);
        let float = decode(&file(FLOAT, 1, 48_000, 32, &0.25_f32.to_le_bytes())).unwrap();
        assert_eq!(float.0, [[0.25], [0.25]]);
    }

    #[test]
    fn refuses_what_it_would_read_wrongly() {
        for bytes in [
            file(PCM, 2, 44_100, 16, &[0; 4]),
            file(PCM, 6, 48_000, 16, &[0; 12]),
            file(PCM, 2, 48_000, 8, &[0; 4]),
            file(PCM, 2, 48_000, 16, &[]),
            file(FLOAT, 1, 48_000, 32, &f32::NAN.to_le_bytes()),
            b"ID3 not a wave file".to_vec(),
        ] {
            assert!(decode(&bytes).is_err());
        }
    }
}
