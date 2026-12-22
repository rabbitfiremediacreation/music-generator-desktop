//! Synthetic songs, and what a master does to their highs.
use super::*;

/// How the samples of a file are stored.
#[derive(Clone, Copy, Debug)]
pub enum Storage {
    Float,
    Pcm16,
    Dithered,
}

pub const STORAGES: [Storage; 3] = [Storage::Float, Storage::Pcm16, Storage::Dithered];
/// Around the level where the noise of 16 bits once passed as music, and far from it.
pub const AMPLITUDES: [f64; 5] = [0.003, 0.063, 0.064, 0.065, 0.8];

/// Half the length of a lowpass in samples: like a codec, and like a resampler, whose edge spans
/// over 2 kHz.
pub const SHARP: usize = 400;
pub const SLOPED: usize = 60;

/// White noise, one second after the longest lowpass.
pub fn white() -> Vec<f64> {
    let mut seed = 7;
    let length = RATE as usize + 2 * SHARP;
    (0..length).map(|_| noise(&mut seed)).collect()
}

/// `samples` plus `gain` times a sustained tone.
pub fn with_tone(samples: &[f64], frequency: f64, gain: f64) -> Vec<f64> {
    let turn = std::f64::consts::TAU * frequency / f64::from(RATE);
    samples
        .iter()
        .enumerate()
        .map(|(frame, sample)| sample + gain * (turn * frame as f64).sin())
        .collect()
}

/// `samples` as pink noise: equally loud in every octave.
pub fn pink(samples: &[f64]) -> Vec<f64> {
    let mut last = [0.0; 3];
    let poles = [
        (0.997_65, 0.099_046),
        (0.963, 0.296_516_4),
        (0.57, 1.052_691_3),
    ];
    samples
        .iter()
        .map(|sample| {
            for (last, (pole, gain)) in last.iter_mut().zip(poles) {
                *last = pole * *last + gain * sample;
            }
            0.1 * (last.iter().sum::<f64>() + 0.1848 * sample)
        })
        .collect()
}

/// `samples` without everything above `cutoff`, with `half` the length of the lowpass.
pub fn cut(samples: &[f64], cutoff: f64, half: usize) -> Vec<f64> {
    let share = 2.0 * cutoff / f64::from(RATE);
    let taps: Vec<f64> = (0..=2 * half)
        .map(|tap| {
            let turn = std::f64::consts::PI * (tap as f64 - half as f64);
            let sinc = if tap == half {
                share
            } else {
                (share * turn).sin() / turn
            };
            let phase = turn / half as f64;
            sinc * (0.42 + 0.5 * phase.cos() + 0.08 * (2.0 * phase).cos())
        })
        .collect();
    samples
        .windows(taps.len())
        .map(|window| window.iter().zip(&taps).map(|(a, b)| a * b).sum())
        .collect()
}

/// `samples` through two lowpasses of 6 dB per octave, each darker the closer `dull` is to 1.
pub fn darkened(samples: &[f64], dull: f64) -> Vec<f64> {
    let mut last = [0.0; 2];
    samples
        .iter()
        .map(|sample| {
            last[0] = dull * last[0] + (1.0 - dull) * sample;
            last[1] = dull * last[1] + (1.0 - dull) * last[0];
            last[1]
        })
        .collect()
}

pub fn store(path: &Path, samples: &[f64], gain: f64, storage: Storage) {
    let format = match storage {
        Storage::Float => WaveFormat::Float32,
        _ => WaveFormat::Pcm16,
    };
    let mut seed = 99;
    let mut file = std::fs::File::create(path).unwrap();
    header(&mut file, format, samples.len() as u64, RATE, 1).unwrap();
    let mut whole = |sample: f64, dither: f64| -> Vec<u8> {
        let dither = dither * 0.5 * (noise(&mut seed) + noise(&mut seed));
        ((sample * 32_767.0 + dither).round() as i16)
            .to_le_bytes()
            .to_vec()
    };
    let bytes: Vec<u8> = samples
        .iter()
        .flat_map(|sample| match storage {
            Storage::Float => ((gain * sample) as f32).to_le_bytes().to_vec(),
            Storage::Pcm16 => whole(gain * sample, 0.0),
            Storage::Dithered => whole(gain * sample, 1.0),
        })
        .collect();
    file.write_all(&bytes).unwrap();
}

/// A dark song with every band, far from the bright references.
pub fn dark(folder: &Path) -> Profile {
    let path = folder.join("dark.wav");
    write(&path, RATE, 3, 0.1, 0.9);
    measure(&path, &work()).unwrap()
}

/// Presence and air of a master of `profile` towards `levels`.
pub fn highs(profile: &Profile, levels: Curve, preset: Preset) -> [f64; 2] {
    let options = Options {
        preset,
        ..towards(levels)
    };
    let gains = balance(profile, preset, &options.goal(&profile.spectrum));
    [gains[2], gains[3]]
}

/// What the four filters with `gains` do to a tone, in decibels.
pub fn filtered(gains: [f64; 4], frequency: f64) -> f64 {
    let bands = [
        (Band::Low, 90.0, gains[0]),
        (Band::Mid, 300.0, gains[1]),
        (Band::High, 5_000.0, gains[2]),
        (Band::High, 10_000.0, gains[3]),
    ];
    let rate = f64::from(RATE);
    let turn = std::f64::consts::TAU * frequency / rate;
    let tone: Vec<_> = (0..RATE / 2)
        .map(|frame| [(turn * f64::from(frame)).sin(); 2])
        .collect();
    let mut block = tone.clone();
    for stage in &mut equalizer(&bands, rate) {
        stage.process(&mut block);
    }
    let settled = |block: &[[f64; 2]]| -> f64 {
        block[RATE as usize / 4..]
            .iter()
            .map(|pair| pair[0] * pair[0])
            .sum()
    };
    10.0 * (settled(&block) / settled(&tone)).log10()
}
