use super::audio_data;
use crate::{
    error::Result,
    stems::wave::{header, WaveFormat},
};
use std::io::Cursor;

/// Reduce a 24-bit WAV to 16 bits with the same number of frames. Every other file stays as it is.
/// Dither turns the lost bits into even noise around -96 dBFS instead of distorting quiet passages.
pub(crate) fn to_pcm16(wav: Vec<u8>) -> Result<Vec<u8>> {
    let Ok((facts, false, start)) = audio_data(&mut Cursor::new(&wav)) else {
        return Ok(wav);
    };
    if facts.bits_per_sample != 24 {
        return Ok(wav);
    }
    let samples = facts.frames as usize * facts.channels as usize;
    let mut reduced = Vec::with_capacity(44 + samples * 2);
    let (rate, channels) = (facts.sample_rate_hz, facts.channels as u16);
    header(
        &mut reduced,
        WaveFormat::Pcm16,
        facts.frames,
        rate,
        channels,
    )?;
    let mut noise = Noise::default();
    for &[low, middle, high] in wav[start as usize..][..samples * 3].as_chunks::<3>().0 {
        let sample = i32::from_le_bytes([0, low, middle, high]) >> 8;
        reduced.extend(reduce(sample, noise.next()).to_le_bytes());
    }
    Ok(reduced)
}

/// Round to 16 bits. Samples that fit without loss, such as silence, stay exact.
fn reduce(sample: i32, noise: i32) -> i16 {
    let noise = if sample % 256 == 0 { 0 } else { noise };
    ((sample + noise + 128) >> 8).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
}

/// Triangular noise of up to one 16-bit step. The fixed sequence gives the same recording the
/// same bytes every time, so it keeps a single content-addressed snapshot.
struct Noise(u64);

impl Default for Noise {
    fn default() -> Self {
        Self(0x9E37_79B9_7F4A_7C15)
    }
}

impl Noise {
    /// Subtract two independent bytes of a xorshift step.
    fn next(&mut self) -> i32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let bytes = self.0.to_be_bytes();
        i32::from(bytes[0]) - i32::from(bytes[1])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(format: WaveFormat, rate: u32, samples: &[i32]) -> Vec<u8> {
        let mut wav = Vec::new();
        header(&mut wav, format, samples.len() as u64 / 2, rate, 2).unwrap();
        for &sample in samples {
            format
                .write_sample(&mut wav, sample as f32 / 8_388_608.0)
                .unwrap();
        }
        wav
    }

    fn reduced(samples: &[i32]) -> Vec<i32> {
        let wav = to_pcm16(wav(WaveFormat::Pcm24, 48_000, samples)).unwrap();
        let (facts, start) = super::super::pcm16_data(&mut Cursor::new(&wav)).unwrap();
        assert_eq!(facts.frames, samples.len() as u64 / 2);
        wav[start as usize..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&bytes| i32::from(i16::from_le_bytes(bytes)))
            .collect()
    }

    #[test]
    fn keeps_exact_samples_and_stays_within_the_range() {
        let exact = [0, 256, -256, 32_767 * 256, -32_768 * 256, 0];
        assert_eq!(reduced(&exact), [0, 1, -1, 32_767, -32_768, 0]);
        assert!(reduced(&[8_388_607; 4_096]).iter().all(|&v| v >= 32_766));
        assert!(reduced(&[-8_388_607; 4_096]).iter().all(|&v| v <= -32_766));
    }

    #[test]
    fn keeps_levels_below_one_step_with_an_even_error() {
        const COUNT: usize = 100_000;
        for level in [-700, -64, 1, 64, 127, 200, 1_000] {
            let output = reduced(&[level; COUNT]);
            let errors = output
                .iter()
                .map(|&v| f64::from(v) - f64::from(level) / 256.0);
            let mean = errors.clone().sum::<f64>() / COUNT as f64;
            let power = errors.map(|error| error * error).sum::<f64>() / COUNT as f64;
            assert!(mean.abs() < 0.01, "{level}: {mean}");
            assert!((0.24..0.26).contains(&power), "{level}: {power}");
        }
    }

    #[test]
    fn leaves_other_formats_alone_and_repeats_its_result() {
        for format in [WaveFormat::Pcm16, WaveFormat::Float32] {
            let source = wav(format, 44_100, &[300, -300]);
            assert_eq!(to_pcm16(source.clone()).unwrap(), source);
        }
        assert_eq!(to_pcm16(b"RIFF".to_vec()).unwrap(), b"RIFF");
        assert_eq!(reduced(&[300; 512]), reduced(&[300; 512]));
    }
}
