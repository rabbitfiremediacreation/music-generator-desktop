use super::{
    model::RATE,
    wave::{header, sample_value, StereoWave, WaveFormat},
};
use crate::{
    error::{message, Error, Result},
    mastering::{
        audio::{Block, Source},
        chain::Chain,
    },
    signal::resample::{Kernel, RADIUS},
};
use std::{
    fs::File,
    io::{BufWriter, Cursor, Write},
    ops::Range,
    path::Path,
};
use tokio_util::sync::CancellationToken;

const BLOCK: u64 = 4096;

pub fn aligned_frames(frames: u64, rate: u32) -> u64 {
    (frames * u64::from(rate) + u64::from(RATE) / 2) / u64::from(RATE)
}

pub(crate) struct WaveOutput {
    pub rate: u32,
    pub channels: u16,
    pub format: WaveFormat,
    pub clip_ceiling: Option<f32>,
    /// Stages for the converted stereo signal, before it is reduced to mono.
    pub finish: Chain,
}

impl WaveOutput {
    /// Empty the block into the file and return its greatest sample.
    fn write(&self, writer: &mut impl Write, block: &mut Block) -> Result<f32> {
        let mut peak = 0.0_f32;
        for pair in block.drain(..) {
            let pair = pair.map(|sample| sample as f32);
            let mono = [(pair[0] + pair[1]) * 0.5];
            let values: &[f32] = if self.channels == 1 { &mono } else { &pair };
            for &value in values {
                if !value.is_finite() {
                    return Err(message("stem_output_invalid"));
                }
                let value = if let Some(ceiling) = self.clip_ceiling {
                    value.clamp(-ceiling, ceiling)
                } else {
                    value
                };
                peak = peak.max(value.abs());
                self.format.write_sample(writer, value)?;
            }
        }
        Ok(peak)
    }
}

/// Change rate, channels and format of a stereo file and return its greatest sample.
/// `progress` receives the finished share.
pub(crate) fn convert(
    from: &Path,
    to: &Path,
    frames: u64,
    mut output: WaveOutput,
    cancel: &CancellationToken,
    mut progress: impl FnMut(f64),
) -> Result<f32> {
    let WaveOutput {
        rate,
        channels,
        format,
        ..
    } = output;
    let mut reader = StereoWave::open(from, frames)?;
    let mut writer = BufWriter::new(File::create(to)?);
    let output_frames = aligned_frames(frames, rate);
    header(&mut writer, format, output_frames, rate, channels)?;
    let filter = if rate == RATE {
        None
    } else {
        Some(Kernel::new(RATE, rate))
    };
    let mut peak = 0.0_f32;
    let mut block = Block::new();
    let mut data = Vec::new();
    let mut samples = Vec::new();
    for position in (0..output_frames).step_by(BLOCK as usize) {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let amount = (output_frames - position).min(BLOCK);
        let first = (position * u64::from(RATE) / u64::from(rate)).saturating_sub(RADIUS as u64);
        let end = ((position + amount) * u64::from(RATE) / u64::from(rate) + RADIUS as u64 + 1)
            .min(frames);
        data.resize((end - first) as usize * 8, 0);
        samples.clear();
        reader.seek(first)?;
        reader.read(&mut data)?;
        for frame in data.as_chunks::<8>().0 {
            samples.push([sample_value(&frame[..4])?, sample_value(&frame[4..])?]);
        }
        for position in position..position + amount {
            let time = position * u64::from(RATE);
            let source = time / u64::from(rate);
            let fraction = (time % u64::from(rate)) as u32;
            let pair = if let Some(kernel) = &filter {
                kernel.frame(&samples, source - first, fraction)
            } else {
                samples[(source - first) as usize]
            };
            block.push(pair.map(f64::from));
        }
        output.finish.process(&mut block);
        peak = peak.max(output.write(&mut writer, &mut block)?);
        progress((position + amount) as f64 / output_frames as f64);
    }
    block.resize(output.finish.latency(), [0.0; 2]);
    output.finish.process(&mut block);
    peak = peak.max(output.write(&mut writer, &mut block)?);
    let bytes_per_frame = u64::from(channels) * u64::from(format.encoding().1 / 8);
    if !(output_frames * bytes_per_frame).is_multiple_of(2) {
        writer.write_all(&[0])?;
    }
    writer.flush()?;
    writer.get_ref().sync_all()?;
    Ok(peak)
}

/// Align the PCM output of an engine to the stereo project timeline and pad any tail with silence.
pub(super) fn align_generated(
    audio: &[u8],
    to: &Path,
    project_frames: u64,
    cancel: &CancellationToken,
) -> Result<()> {
    let (facts, start) = crate::audio_facts::pcm16_data(&mut Cursor::new(audio))?;
    if !(24_000..=48_000).contains(&facts.sample_rate_hz) || !matches!(facts.channels, 1 | 2) {
        return Err(message("stem_output_alignment"));
    }
    let engine_rate = u64::from(facts.sample_rate_hz);
    let frame_bytes = facts.channels as usize * 2;
    let aligned = (facts.frames * u64::from(RATE) + engine_rate / 2) / engine_rate;
    // A few latent frames may be added or dropped when the engine quantizes the duration.
    if aligned.abs_diff(project_frames) > u64::from(RATE) / 2 {
        return Err(message("stem_layer_generated_length"));
    }
    let pcm = &audio[start as usize..][..facts.frames as usize * frame_bytes];
    align(
        to,
        project_frames,
        aligned.min(project_frames),
        facts.sample_rate_hz,
        facts.frames,
        cancel,
        |range, samples| {
            samples.extend(
                pcm[range.start as usize * frame_bytes..range.end as usize * frame_bytes]
                    .chunks_exact(frame_bytes)
                    .map(|frame| {
                        let left = i16::from_le_bytes([frame[0], frame[1]]);
                        let right =
                            i16::from_le_bytes([frame[frame_bytes - 2], frame[frame_bytes - 1]]);
                        [f32::from(left) / 32768.0, f32::from(right) / 32768.0]
                    }),
            );
            Ok(())
        },
    )
}

/// Count the project frames needed to retain the complete source interval.
pub(super) fn project_frames(frames: u64, rate: u32) -> u64 {
    (frames * u64::from(RATE)).div_ceil(u64::from(rate))
}

/// Resample only the selected source frames. Filter edges stay inside the selection.
pub(super) fn align_source(
    source: &mut Source,
    range: Range<u64>,
    to: &Path,
    frames: u64,
    cancel: &CancellationToken,
) -> Result<()> {
    if range.is_empty() || range.end > source.frames {
        return Err(message("stem_range"));
    }
    let count = range.end - range.start;
    let aligned = project_frames(count, source.rate);
    if aligned > frames {
        return Err(message("stem_layer_length"));
    }
    let mut block = Block::new();
    align(
        to,
        frames,
        aligned,
        source.rate,
        count,
        cancel,
        |window, samples| {
            source.select(range.start + window.start..range.start + window.end)?;
            while samples.len() < (window.end - window.start) as usize {
                source.read(&mut block)?;
                samples.extend(block.iter().map(|pair| pair.map(|sample| sample as f32)));
            }
            Ok(())
        },
    )
}

/// Write a zero-delay stereo float WAV, extending a shorter signal with silence.
fn align(
    to: &Path,
    project_frames: u64,
    aligned: u64,
    source_rate: u32,
    source_frames: u64,
    cancel: &CancellationToken,
    mut read: impl FnMut(Range<u64>, &mut Vec<[f32; 2]>) -> Result<()>,
) -> Result<()> {
    let mut writer = BufWriter::new(File::create(to)?);
    let format = WaveFormat::Float32;
    header(&mut writer, format, project_frames, RATE, 2)?;
    let filter = (source_rate != RATE).then(|| Kernel::new(source_rate, RATE));
    let rate = u64::from(source_rate);
    let mut samples = Vec::new();
    for position in (0..aligned).step_by(BLOCK as usize) {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let end = (position + BLOCK).min(aligned);
        let first = (position * rate / u64::from(RATE)).saturating_sub(RADIUS as u64);
        let last = (end * rate / u64::from(RATE) + RADIUS as u64 + 1).min(source_frames);
        samples.clear();
        read(first..last, &mut samples)?;
        for frame in position..end {
            let time = frame * rate;
            let center = time / u64::from(RATE) - first;
            let fraction = (time % u64::from(RATE)) as u32;
            let pair = match &filter {
                Some(kernel) => kernel.frame(&samples, center, fraction),
                None => samples[center as usize],
            };
            for value in pair {
                if !value.is_finite() {
                    return Err(message("stem_output_invalid"));
                }
                format.write_sample(&mut writer, value)?;
            }
        }
    }
    writer.flush()?;
    let size = writer.get_ref().metadata()?.len() + (project_frames - aligned) * 8;
    writer.get_ref().set_len(size)?;
    writer.get_ref().sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_pcm_aligns_stereo_and_preserves_project_length() {
        let mut input = Vec::new();
        let frames = 480;
        header(&mut input, WaveFormat::Pcm16, frames, 48_000, 2).unwrap();
        for _ in 0..frames {
            input.extend(8192i16.to_le_bytes());
            input.extend((-16384i16).to_le_bytes());
        }
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("layer.wav");
        let cancel = CancellationToken::new();
        let project_frames = 445;
        align_generated(&input, &path, project_frames, &cancel).unwrap();
        let mut wave = StereoWave::open(&path, project_frames).unwrap();
        let mut data = [0; 16];
        wave.seek(440).unwrap();
        wave.read(&mut data).unwrap();
        assert!((sample_value(&data[..4]).unwrap() - 0.25).abs() < 1e-6);
        assert!((sample_value(&data[4..8]).unwrap() + 0.5).abs() < 1e-6);
        assert_eq!(data[8..], [0; 8]);
        assert_eq!(
            align_generated(&input, &path, u64::from(RATE), &cancel)
                .unwrap_err()
                .to_string(),
            "stem_layer_generated_length"
        );
    }

    #[test]
    fn generated_mono_fills_both_sides_at_every_voice_rate() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("layer.wav");
        let cancel = CancellationToken::new();
        for rate in [24_000, 32_000, 40_000, 48_000] {
            let mut input = Vec::new();
            let frames = rate / 10;
            header(&mut input, WaveFormat::Pcm16, frames.into(), rate, 1).unwrap();
            for frame in 0..frames {
                let phase = std::f64::consts::TAU * 440.0 * f64::from(frame) / f64::from(rate);
                input.extend(((phase.sin() * 16_384.0) as i16).to_le_bytes());
            }
            align_generated(&input, &path, 4_410, &cancel).unwrap();
            let mut wave = StereoWave::open(&path, 4_410).unwrap();
            wave.seek(2_000).unwrap();
            for frame in 2_000..2_100 {
                let mut data = [0; 8];
                wave.read(&mut data).unwrap();
                let phase = std::f64::consts::TAU * 440.0 * f64::from(frame) / f64::from(RATE);
                let expected = phase.sin() as f32 * 0.5;
                assert_eq!(data[..4], data[4..]);
                assert!((sample_value(&data[..4]).unwrap() - expected).abs() < 1e-3);
            }
        }
    }

    #[test]
    fn rate_conversion_uses_one_shared_frame_count() {
        assert_eq!(aligned_frames(44_100, 48_000), 48_000);
        assert_eq!(aligned_frames(1_100, 48_000), 1_197);
    }

    #[test]
    fn rate_conversion_clamps_overshoots_at_the_output_ceiling() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("source.wav");
        let output = root.path().join("converted.wav");
        let mut file = File::create(&source).unwrap();
        let frames = 128;
        header(&mut file, WaveFormat::Float32, frames, RATE, 2).unwrap();
        for frame in 0..frames {
            let value = if frame < frames / 2 { 0.5_f32 } else { 0.0_f32 };
            file.write_all(&value.to_le_bytes()).unwrap();
            file.write_all(&(-value).to_le_bytes()).unwrap();
        }
        drop(file);
        let cancel = CancellationToken::new();
        let convert_peak = |clip_ceiling| {
            convert(
                &source,
                &output,
                frames,
                WaveOutput {
                    rate: 48_000,
                    channels: 2,
                    format: WaveFormat::Float32,
                    clip_ceiling,
                    finish: Chain::default(),
                },
                &cancel,
                |_| {},
            )
            .unwrap()
        };
        assert!(convert_peak(None) > 0.5);
        assert_eq!(convert_peak(Some(0.5)), 0.5);
    }
}
