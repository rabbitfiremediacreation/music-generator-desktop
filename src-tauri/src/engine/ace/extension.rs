use crate::{
    audio_facts::{crossfade_pcm16, pcm16_data},
    error::{message, Result},
    types::{ExtensionOptions, ExtensionTransition},
};
use serde_json::{json, Value};
use std::{
    io::{Cursor, Read, Seek, SeekFrom},
    path::Path,
};
use tokio::io::{AsyncReadExt, AsyncSeekExt};

mod rejection;
mod tail;

use rejection::Rejection;

const LEGACY: ExtensionOptions = ExtensionOptions {
    seconds: 30,
    transition: ExtensionTransition::End,
    cut_seconds: None,
    crossfade_ms: None,
};
const RATE: u32 = 48_000;
const FRAME_BYTES: usize = 4;
const LATENT_FRAMES: u64 = 1_920;
const PATCH_FRAMES: u64 = 2 * LATENT_FRAMES;

pub(crate) struct Extension {
    source_frames: u64,
    output_frames: u64,
    source_offset: u64,
    start: u64,
    cut: u64,
}

impl Extension {
    pub(crate) fn read(
        input: &mut (impl Read + Seek),
        options: Option<ExtensionOptions>,
    ) -> Result<Self> {
        let (facts, source_offset) =
            pcm16_data(input).map_err(|_| message("extend_source_format"))?;
        if facts.sample_rate_hz != RATE || facts.channels != 2 {
            return Err(message("extend_source_format"));
        }
        let options = options.unwrap_or(LEGACY);
        let seconds = options.seconds;
        if seconds == 0
            || facts.duration_seconds + f64::from(seconds) > super::render_options::MAX_SECONDS
        {
            return Err(message("extend_source_duration"));
        }
        let invalid = || message("extend_transition_invalid");
        let cut = match options.transition {
            ExtensionTransition::Auto => tail::cut(input, source_offset, facts.frames)?,
            ExtensionTransition::Manual => {
                let time = options.cut_seconds.ok_or_else(invalid)?;
                let frame = (time * f64::from(RATE)).round() as u64;
                if !(1..=facts.frames).contains(&frame) {
                    return Err(invalid());
                }
                frame
            }
            ExtensionTransition::End => facts.frames,
        };
        let fade_ms = match options.transition {
            ExtensionTransition::End => 0,
            _ => options.crossfade_ms.unwrap_or(200),
        };
        if fade_ms > 2_000 {
            return Err(invalid());
        }
        Ok(Self {
            source_frames: facts.frames,
            output_frames: facts.frames + u64::from(seconds * RATE),
            source_offset,
            start: cut.saturating_sub(u64::from(fade_ms * RATE / 1_000)),
            cut,
        })
    }

    pub(crate) fn output_duration(&self) -> f64 {
        self.output_frames as f64 / f64::from(RATE)
    }

    /// Request complete pairs of 40 ms latent frames. For fractional sources
    /// leave 1 ms for the runner's f32 padding math. Losing one sample there
    /// can shorten the tiled VAE output by an entire 80 ms patch.
    fn repaint_end(&self) -> f64 {
        let mut end = self.output_frames.next_multiple_of(PATCH_FRAMES);
        if !self.source_frames.is_multiple_of(u64::from(RATE)) {
            end += u64::from(RATE / 1_000);
        }
        (end as f64 / f64::from(RATE)).min(super::render_options::MAX_SECONDS)
    }

    pub(crate) fn configure(&self, request: &mut Value) {
        request["task_type"] = json!("repaint");
        request["repainting_start"] = json!(self.start as f64 / f64::from(RATE));
        request["repainting_end"] = json!(self.repaint_end());
    }

    /// Locate the PCM data of a render that is long enough and has sound after the source.
    fn inspect(&self, wav: &[u8]) -> std::result::Result<usize, Rejection> {
        let (facts, offset) = pcm16_data(&mut Cursor::new(wav)).map_err(|_| Rejection::Format)?;
        if facts.sample_rate_hz != RATE || facts.channels != 2 {
            return Err(Rejection::Format);
        }
        if facts.frames < self.output_frames {
            return Err(Rejection::Length);
        }
        let data = offset as usize;
        let [start, end] = [self.source_frames, self.output_frames]
            .map(|frames| data + frames as usize * FRAME_BYTES);
        if wav[start..end].iter().all(|&byte| byte == 0) {
            return Err(Rejection::Silent);
        }
        Ok(data)
    }

    /// ACE-Step normalizes the whole render. Restore the source through the cut,
    /// mixing only the selected overlap at matching timestamps in the two takes.
    pub(crate) async fn finish(&self, source: &Path, wav: &mut Vec<u8>) -> Result<()> {
        let data = self.inspect(wav).map_err(Rejection::report)?;
        let start = data + self.start as usize * FRAME_BYTES;
        let cut = data + self.cut as usize * FRAME_BYTES;
        let size = self.output_frames as usize * FRAME_BYTES;
        let end = data + size;
        let mut input = tokio::fs::File::open(source).await?;
        input.seek(SeekFrom::Start(self.source_offset)).await?;
        let incoming = wav[start..cut].to_vec();
        input.read_exact(&mut wav[data..cut]).await?;
        crossfade_pcm16(&mut wav[start..cut], &incoming, 2);
        wav.truncate(end);
        wav[data - 4..data].copy_from_slice(&(size as u32).to_le_bytes());
        wav[4..8].copy_from_slice(&((end - 8) as u32).to_le_bytes());
        Ok(())
    }
}
