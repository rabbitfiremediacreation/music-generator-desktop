//! The finished song: loudness, soft clipping and a 24-bit WAV file.

use anyhow::{ensure, Result};
use std::{
    f64::consts::PI,
    fs::File,
    io::{BufWriter, Write},
    path::Path,
};

pub const RATE: usize = 48_000;
const CHANNELS: usize = 2;
const TARGET_LUFS: f64 = -16.0;
const ABSOLUTE_GATE_LUFS: f64 = -70.0;
const LOUDNESS_OFFSET: f64 = -0.691;
/// Loudness is measured in 400 ms blocks that advance by a quarter.
const HOP: usize = RATE / 10;
const HOPS_PER_BLOCK: usize = 4;
/// Samples far beyond full scale mean that the decoder failed.
const LARGEST_SAMPLE: f32 = 32.0;

/// BS.1770 K-weighting at 48 kHz as two second-order sections: `b0 b1 b2 a1 a2`.
const K_WEIGHTING: [[f64; 5]; 2] = [
    [
        1.53512485958697,
        -2.69169618940638,
        1.19839281085285,
        -1.69065929318241,
        0.73248077421585,
    ],
    [1.0, -2.0, 1.0, -1.99004745483398, 0.99007225036621],
];

#[derive(Clone, Copy, Default)]
struct KWeighting([[f64; 2]; 2]);

impl KWeighting {
    fn filter(&mut self, mut x: f64) -> f64 {
        for (state, [b0, b1, b2, a1, a2]) in self.0.iter_mut().zip(K_WEIGHTING) {
            let y = b0 * x + state[0];
            state[0] = b1 * x - a1 * y + state[1];
            state[1] = b2 * x - a2 * y;
            x = y;
        }
        x
    }
}

/// Gated loudness of interleaved stereo. Silence has none.
fn loudness(audio: &[f32]) -> Option<f64> {
    let mut filters = [KWeighting::default(); CHANNELS];
    let mut powers = audio.as_chunks::<CHANNELS>().0.iter().map(|frame| {
        let weighted = filters
            .iter_mut()
            .zip(frame)
            .map(|(filter, x)| filter.filter(f64::from(*x)).powi(2));
        weighted.sum::<f64>()
    });
    let frames = audio.len() / CHANNELS;
    let hops: Vec<f64> = (0..(frames / HOP).max(HOPS_PER_BLOCK))
        .map(|_| powers.by_ref().take(HOP).sum::<f64>() / HOP as f64)
        .collect();
    let gate = 10f64.powf((ABSOLUTE_GATE_LUFS - LOUDNESS_OFFSET) / 10.0);
    let blocks = hops
        .windows(HOPS_PER_BLOCK)
        .map(|block| block.iter().sum::<f64>() / HOPS_PER_BLOCK as f64);
    let audible: Vec<f64> = blocks.filter(|power| *power > gate).collect();
    let mean = |powers: &[f64]| powers.iter().sum::<f64>() / powers.len() as f64;
    if audible.is_empty() {
        return None;
    }
    let relative = mean(&audible) * 0.1;
    let gated: Vec<f64> = audible
        .into_iter()
        .filter(|power| *power >= relative)
        .collect();
    Some(LOUDNESS_OFFSET + 10.0 * mean(&gated).log10())
}

/// Windowed-sinc low-pass for the fourfold oversampling around the soft clipper.
struct Resampler([f32; Resampler::TAPS]);

impl Resampler {
    const FACTOR: usize = 4;
    const REACH: usize = 135;
    const TAPS: usize = 2 * Self::REACH + 1;
    const ZERO_CROSSINGS: f64 = 32.0;
    const ROLLOFF: f64 = 0.95;

    fn new() -> Self {
        let scale = Self::ROLLOFF / Self::FACTOR as f64;
        Self(std::array::from_fn(|index| {
            let phase = (index as f64 - Self::REACH as f64) * scale;
            let sinc = if phase == 0.0 {
                1.0
            } else {
                (PI * phase).sin() / (PI * phase)
            };
            let window = (phase.clamp(-Self::ZERO_CROSSINGS, Self::ZERO_CROSSINGS) * PI / 64.0)
                .cos()
                .powi(2);
            (sinc * window * scale) as f32
        }))
    }

    /// Four output samples per input sample; the signal is silent outside `x`.
    fn up(&self, x: &[f32]) -> Vec<f32> {
        let mut y = vec![0.0; x.len() * Self::FACTOR + 2 * Self::REACH];
        for (index, sample) in x.iter().enumerate() {
            let gain = sample * Self::FACTOR as f32;
            let reached = &mut y[index * Self::FACTOR..][..Self::TAPS];
            reached
                .iter_mut()
                .zip(&self.0)
                .for_each(|(y, tap)| *y += gain * tap);
        }
        y
    }

    /// Undo `up`, whose output carries `REACH` extra samples on both sides.
    fn down(&self, x: &[f32]) -> Vec<f32> {
        let count = (x.len() - 2 * Self::REACH) / Self::FACTOR;
        (0..count)
            .map(|index| {
                x[index * Self::FACTOR..][..Self::TAPS]
                    .iter()
                    .zip(&self.0)
                    .map(|(x, tap)| x * tap)
                    .sum()
            })
            .collect()
    }
}

/// Bend peaks above -2 dBFS towards full scale.
fn soft_knee(x: f32) -> f32 {
    let (ceiling, knee) = (10f32.powf(-0.01 / 20.0), 10f32.powf(-2.0 / 20.0));
    let room = ceiling - knee;
    match x.abs() {
        size if size > knee => (ceiling - room * (-(size - knee) / room).exp()).copysign(x),
        _ => x,
    }
}

/// Apply the gain and the soft clipper to one channel of interleaved stereo.
fn master(audio: &[f32], channel: usize, gain: f32) -> Vec<f32> {
    let resampler = Resampler::new();
    let samples: Vec<f32> = audio
        .iter()
        .skip(channel)
        .step_by(CHANNELS)
        .map(|x| x * gain)
        .collect();
    let mut up = resampler.up(&samples);
    up.iter_mut().for_each(|x| *x = soft_knee(*x));
    resampler
        .down(&up)
        .into_iter()
        .map(|x| x.clamp(-1.0, 1.0))
        .collect()
}

fn header(frames: usize) -> Result<[u8; 44]> {
    const SAMPLE_BYTES: usize = 3;
    let frame_bytes = CHANNELS * SAMPLE_BYTES;
    let bytes = u32::try_from(frames * frame_bytes)?;
    let mut header = [0; 44];
    let fields: [&[u8]; 13] = [
        b"RIFF",
        &(bytes + 36).to_le_bytes(),
        b"WAVE",
        b"fmt ",
        &16u32.to_le_bytes(),
        &1u16.to_le_bytes(),
        &(CHANNELS as u16).to_le_bytes(),
        &(RATE as u32).to_le_bytes(),
        &((RATE * frame_bytes) as u32).to_le_bytes(),
        &(frame_bytes as u16).to_le_bytes(),
        &(8 * SAMPLE_BYTES as u16).to_le_bytes(),
        b"data",
        &bytes.to_le_bytes(),
    ];
    header.copy_from_slice(&fields.concat());
    Ok(header)
}

/// Write interleaved stereo at the loudness of the official listening export.
pub fn write_wav(audio: &[f32], path: &Path) -> Result<()> {
    ensure!(
        audio.iter().all(|x| x.abs() <= LARGEST_SAMPLE),
        "The audio decoder returned damaged samples"
    );
    let gain = loudness(audio).map_or(1.0, |level| 10f64.powf((TARGET_LUFS - level) / 20.0)) as f32;
    let (left, right) = std::thread::scope(|scope| {
        let left = scope.spawn(|| master(audio, 0, gain));
        let right = master(audio, 1, gain);
        (left.join().expect("mastering does not panic"), right)
    });
    let mut file = BufWriter::new(File::create(path)?);
    file.write_all(&header(left.len())?)?;
    for sample in left
        .iter()
        .zip(&right)
        .flat_map(|(left, right)| [left, right])
    {
        let value = (sample * 8_388_608.0).round_ties_even().min(8_388_607.0) as i32;
        file.write_all(&value.to_le_bytes()[..3])?;
    }
    Ok(file.into_inner()?.sync_all()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(amplitude: f32) -> Vec<f32> {
        let sample = |index: usize| {
            amplitude * (index as f32 * 997.0 * std::f32::consts::TAU / RATE as f32).sin()
        };
        (0..RATE)
            .flat_map(|index| [sample(index); CHANNELS])
            .collect()
    }

    /// BS.1770 defines a full-scale 997 Hz tone in one channel as -3.01 LUFS.
    #[test]
    fn measures_the_reference_tone() {
        assert!((loudness(&tone(1.0)).unwrap() - 0.0).abs() < 0.05);
        assert!((loudness(&tone(0.1)).unwrap() + 20.0).abs() < 0.05);
        assert_eq!(loudness(&vec![0.0; 2 * RATE]), None);
    }

    #[test]
    fn mastering_keeps_quiet_audio_and_bounds_loud_audio() {
        let quiet = tone(0.2);
        let mastered = master(&quiet, 0, 1.0);
        assert_eq!(mastered.len(), RATE);
        let error = mastered[200..RATE - 200]
            .iter()
            .zip(quiet.iter().step_by(2).skip(200));
        assert!(error.map(|(a, b)| (a - b).abs()).fold(0.0, f32::max) < 1e-3);
        assert!(master(&tone(0.2), 0, 20.0).iter().all(|x| x.abs() <= 1.0));
    }

    #[test]
    fn writes_24_bit_stereo() {
        let path = std::env::temp_dir().join(format!("flash-mlx-{}.wav", std::process::id()));
        write_wav(&tone(0.1), &path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        std::fs::remove_file(&path).unwrap();
        assert_eq!(bytes.len(), 44 + RATE * 6);
        assert_eq!((&bytes[..4], bytes[34]), (&b"RIFF"[..], 24));
        assert!(write_wav(&[f32::NAN, 0.0], &path).is_err());
    }
}
