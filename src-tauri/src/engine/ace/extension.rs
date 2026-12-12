use crate::{
    audio_facts::pcm16_data,
    error::{message, Result},
};
use serde_json::{json, Value};
use std::{
    io::{Cursor, Read, Seek, SeekFrom},
    path::Path,
};
use tokio::io::{AsyncReadExt, AsyncSeekExt};

pub(super) const SECONDS: u32 = 30;
const RATE: u32 = 48_000;
const FRAME_BYTES: usize = 4;
const PATCH_FRAMES: u64 = 2 * 1_920;

pub(crate) struct Extension {
    source_frames: u64,
    source_offset: u64,
}

impl Extension {
    pub(crate) fn read(input: &mut (impl Read + Seek)) -> Result<Self> {
        let (facts, source_offset) =
            pcm16_data(input).map_err(|_| message("extend_source_format"))?;
        if facts.sample_rate_hz != RATE || facts.channels != 2 {
            return Err(message("extend_source_format"));
        }
        if facts.duration_seconds + f64::from(SECONDS) > super::render_options::MAX_SECONDS {
            return Err(message("extend_source_duration"));
        }
        Ok(Self {
            source_frames: facts.frames,
            source_offset,
        })
    }

    pub(crate) fn source_duration(&self) -> f64 {
        self.source_frames as f64 / f64::from(RATE)
    }

    fn output_frames(&self) -> u64 {
        self.source_frames + u64::from(SECONDS * RATE)
    }

    /// Request complete pairs of 40 ms latent frames. For fractional sources
    /// leave 1 ms for the runner's f32 padding math. Losing one sample there
    /// can shorten the tiled VAE output by an entire 80 ms patch.
    fn repaint_end(&self) -> f64 {
        let mut end = self.output_frames().next_multiple_of(PATCH_FRAMES);
        if !self.source_frames.is_multiple_of(u64::from(RATE)) {
            end += u64::from(RATE / 1_000);
        }
        (end as f64 / f64::from(RATE)).min(super::render_options::MAX_SECONDS)
    }

    pub(crate) fn configure(&self, request: &mut Value) {
        request["task_type"] = json!("repaint");
        request["repainting_start"] = json!(self.source_duration());
        request["repainting_end"] = json!(self.repaint_end());
    }

    /// ACE-Step normalizes the whole render and rounds to latent frames. Restore
    /// the exact source PCM in place and trim only the excess generated frames.
    pub(crate) async fn finish(&self, source: &Path, wav: &mut Vec<u8>) -> Result<()> {
        let invalid = || message("extend_result_invalid");
        let (facts, offset) = pcm16_data(&mut Cursor::new(&*wav)).map_err(|_| invalid())?;
        let frames = self.output_frames();
        if facts.sample_rate_hz != RATE || facts.channels != 2 || facts.frames < frames {
            return Err(invalid());
        }
        let data = offset as usize;
        let seam = data + self.source_frames as usize * FRAME_BYTES;
        let size = frames as usize * FRAME_BYTES;
        let end = data + size;
        if wav[seam..end].iter().all(|&byte| byte == 0) {
            return Err(invalid());
        }
        let mut input = tokio::fs::File::open(source).await?;
        input.seek(SeekFrom::Start(self.source_offset)).await?;
        input.read_exact(&mut wav[data..seam]).await?;
        wav.truncate(end);
        wav[data - 4..data].copy_from_slice(&(size as u32).to_le_bytes());
        wav[4..8].copy_from_slice(&((end - 8) as u32).to_le_bytes());
        Ok(())
    }
}
