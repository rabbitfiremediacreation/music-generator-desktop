//! What the app remembers about the audio of a recording.
use crate::{
    audio_decode::MAX_SECONDS,
    error::{message, Error, Result},
    mastering::audio::{Block, Source},
};
use sha2::{Digest, Sha256};
use std::path::Path;
use tokio_util::sync::CancellationToken;

/// Bars in the waveform of a recording.
const BARS: usize = 160;

pub(super) struct Measured {
    pub seconds: f64,
    pub peaks: Vec<f32>,
    /// Identifies the sound itself, whatever file name, tags or lossless format it came with.
    pub hash: String,
}

/// Read a whole WAV file once.
pub(super) fn measure(wav: &Path, cancel: &CancellationToken) -> Result<Measured> {
    let mut source = Source::open(wav).map_err(|_| message("training_audio_format"))?;
    let (frames, rate) = (source.frames, source.rate);
    if frames > MAX_SECONDS * u64::from(rate) {
        return Err(message("training_audio_length"));
    }
    let mut hash = Sha256::new_with_prefix(rate.to_le_bytes());
    let mut peaks = vec![0.0_f32; BARS];
    let (mut block, mut position) = (Block::new(), 0);
    loop {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        source
            .read(&mut block)
            .map_err(|_| message("training_audio_format"))?;
        if block.is_empty() {
            break;
        }
        for pair in &block {
            let pair = pair.map(|sample| sample as f32);
            let bar = &mut peaks[(position * BARS as u64 / frames) as usize];
            *bar = bar.max(pair[0].abs()).max(pair[1].abs());
            hash.update(pair[0].to_le_bytes());
            hash.update(pair[1].to_le_bytes());
            position += 1;
        }
    }
    Ok(Measured {
        seconds: frames as f64 / f64::from(rate),
        peaks,
        hash: format!("{:x}", hash.finalize()),
    })
}
