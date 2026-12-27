//! Decode compressed sources at their recorded rate and precision for sample-accurate seeking.
use crate::{
    audio_decode,
    error::{message, Error, Result},
    stems::wave::{header, WaveFormat},
};
use std::{
    fs::File,
    io::{BufReader, BufWriter, Seek, Write},
    path::Path,
};
use symphonia::core::codecs::registry::CodecRegistry;
use tokio_util::sync::CancellationToken;

/// Preserve the existing M4A system decoder's handling of edit lists when available.
pub(super) async fn m4a(
    root: &Path,
    input: &Path,
    output: &Path,
    cancel: &CancellationToken,
) -> Result<()> {
    match crate::audio_export::decode_float(root, input, output, cancel).await {
        Err(Error::Message(code)) if code == "stem_source_decode" => {
            let (input, output, cancel) = (input.to_owned(), output.to_owned(), cancel.clone());
            audio_decode::blocking(move || float_wave(&input, &output, &cancel)).await
        }
        result => result,
    }
}

/// Symphonia 0.6 ignores MP4 edits. The audio track clock counts samples in ordinary
/// M4A recordings, including AAC encoder priming but excluding the last packet's padding.
fn m4a_frames(input: &Path, rate: u32) -> Option<std::ops::Range<u64>> {
    if input.extension()? != "m4a" {
        return None;
    }
    let movie = mp4parse::read_mp4(&mut BufReader::new(File::open(input).ok()?)).ok()?;
    let track = movie
        .tracks
        .iter()
        .find(|track| track.track_type == mp4parse::TrackType::Audio)?;
    let scale = track.timescale?.0;
    let frames = |ticks: u64| ticks.checked_mul(u64::from(rate))?.checked_div(scale);
    let start = frames(track.media_time?.0)?;
    let end = frames(track.duration?.0)?;
    (start < end).then_some(start..end)
}

/// Write one packet at a time and derive the header from the actual decoded frame count.
pub(super) fn float_wave(input: &Path, output: &Path, cancel: &CancellationToken) -> Result<()> {
    let mut codecs = CodecRegistry::new();
    symphonia::default::register_enabled_codecs(&mut codecs);
    codecs.register_audio_decoder::<symphonia_opus::OpusDecoder>();
    let mut writer = BufWriter::new(File::create(output)?);
    let mut selection = None;
    let mut position = 0_u64;
    let mut shape = None;
    let mut frames = 0;
    let mut samples = Vec::<f32>::new();
    let format = WaveFormat::Float32;
    audio_decode::packets(
        Box::new(File::open(input)?),
        &codecs,
        audio_decode::PacketPolicy::PreserveMp3Timing,
        |_| message("stem_source_decode"),
        |audio, range, length| {
            if cancel.is_cancelled() {
                return Err(Error::Cancelled);
            }
            let rate = audio.spec().rate();
            let selection =
                selection.get_or_insert_with(|| m4a_frames(input, rate).unwrap_or(0..u64::MAX));
            let offset = |frame: u64| {
                range.start + frame.saturating_sub(position).min(range.len() as u64) as usize
            };
            let selected = offset(selection.start)..offset(selection.end);
            position += range.len() as u64;
            if selected.is_empty() {
                return Ok(());
            }
            let channels = audio.num_planes();
            if !(8000..=192000).contains(&rate) || !matches!(channels, 1 | 2) {
                return Err(message("stem_source_decode"));
            }
            let channels = channels as u16;
            if shape.is_none() {
                if let (Some(total), Some(folder)) = (length, output.parent()) {
                    let bytes = total.saturating_mul(u64::from(channels) * 4);
                    crate::download::ensure_space(folder, bytes.saturating_add(56))?;
                }
                header(&mut writer, format, 0, rate, channels)?;
                shape = Some((rate, channels));
            }
            frames += selected.len() as u64;
            if shape != Some((rate, channels))
                || frames * u64::from(channels) * 4 > u64::from(u32::MAX - 48)
            {
                return Err(message("stem_source_decode"));
            }
            audio.copy_to_vec_interleaved(&mut samples);
            let stride = usize::from(channels);
            for &sample in &samples[selected.start * stride..selected.end * stride] {
                format.write_sample(&mut writer, sample)?;
            }
            Ok(())
        },
    )?;
    let (rate, channels) = shape.ok_or_else(|| message("stem_source_decode"))?;
    writer.rewind()?;
    header(&mut writer, format, frames, rate, channels)?;
    writer.flush()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mastering::audio::Source;

    #[test]
    fn both_m4a_codecs_decode_when_no_system_converter_is_installed() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/analysis");
        let root = tempfile::tempdir().unwrap();
        let output = root.path().join("decoded.wav");
        for (name, channels) in [("tone-aac.m4a", 1), ("tone-alac.m4a", 2)] {
            float_wave(&dir.join(name), &output, &CancellationToken::new()).unwrap();
            let audio = Source::open(&output).unwrap();
            assert_eq!((audio.rate, audio.channels), (44100, channels));
            assert_eq!(audio.frames, 22050, "{name}");
        }
    }
}
