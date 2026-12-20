//! Mixes with another sample rate or channel count than the project.
use super::{Render, WaveFormat, RATE};
use crate::{
    error::Result,
    mastering::chain::Chain,
    stems::resample::{convert, WaveOutput},
};
use std::path::Path;
use tokio_util::sync::CancellationToken;

impl Render<'_> {
    /// Write the mix with this rate and channel count and return its greatest sample.
    /// A new rate would raise the peaks behind the maximizer again, so it works on the converted mix.
    /// The progress counts the frames of the mix. Mixing and converting take half of them each.
    pub fn write_as(
        &self,
        path: &Path,
        rate: u32,
        channels: u16,
        cancel: &CancellationToken,
        mut progress: impl FnMut(u64),
    ) -> Result<f32> {
        if rate == RATE && channels == 2 {
            return self.write(path, cancel, progress);
        }
        let intermediate = path.with_extension("mix.wav");
        let (before, after) = if rate == RATE {
            (self.maximizer(RATE), Chain::default())
        } else {
            (Chain::default(), self.maximizer(rate))
        };
        Render {
            format: WaveFormat::Float32,
            ..*self
        }
        .write_through(&intermediate, before, cancel, |frames| progress(frames / 2))?;
        let output = WaveOutput {
            rate,
            channels,
            format: self.format,
            clip_ceiling: self.clip_ceiling(),
            finish: after,
        };
        let mixed = self.end - self.first;
        let frames = self.prefix + mixed;
        let peak = convert(&intermediate, path, frames, output, cancel, |share| {
            progress(mixed / 2 + ((mixed - mixed / 2) as f64 * share) as u64);
        })?;
        std::fs::remove_file(intermediate)?;
        Ok(peak)
    }
}
