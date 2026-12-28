use super::{decode, Alignment, AudioInfo};
use crate::{
    error::{message, Error, Result},
    mastering::audio::{Block, Source},
    stems::resample,
};
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

const PEAKS: u64 = 160;

/// Only M4A needs a persistent WAV for playback and the current separation runner.
pub(super) async fn staged(
    root: &Path,
    input: PathBuf,
    extension: &str,
    alignment: Option<Alignment>,
    cancel: &CancellationToken,
) -> Result<(AudioInfo, bool)> {
    let decoded = input.with_file_name("decoded.wav");
    let keep = extension == "m4a";
    let temporary = !matches!(extension, "wav" | "m4a");
    if keep {
        decode::m4a(root, &input, &decoded, cancel).await?;
    }
    let cancel = cancel.clone();
    crate::audio_decode::blocking(move || {
        if temporary {
            decode::float_wave(&input, &decoded, &cancel)?;
        }
        let path = if temporary || keep { &decoded } else { &input };
        let audio = wave(path, alignment, &cancel)?;
        if temporary {
            std::fs::remove_file(decoded)?;
        }
        Ok((audio, keep))
    })
    .await
}

/// Scan every sample, including the tail, using the same integer bucket boundaries as the runner.
fn wave(
    path: &Path,
    alignment: Option<Alignment>,
    cancel: &CancellationToken,
) -> Result<AudioInfo> {
    let invalid = |_| message("stem_source_decode");
    let mut source = Source::open(path).map_err(invalid)?;
    let mut peaks = vec![0.0_f32; PEAKS as usize];
    let mut block = Block::new();
    let mut position = 0;
    while position < source.frames {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        source.read(&mut block).map_err(invalid)?;
        for &[left, right] in &block {
            position += 1;
            let index = (position * PEAKS - 1) / source.frames;
            let peak = &mut peaks[index as usize];
            let value = left.abs().max(right.abs()) as f32;
            if !value.is_finite() {
                return Err(message("stem_source_decode"));
            }
            *peak = peak.max(value);
        }
    }
    if let Some(target) = alignment {
        let range = 0..source.frames;
        resample::align_source(&mut source, range, &target.output, target.frames, cancel)?;
    }
    Ok(AudioInfo {
        rate: source.rate,
        frames: source.frames,
        channels: source.channels.into(),
        peaks,
    })
}
