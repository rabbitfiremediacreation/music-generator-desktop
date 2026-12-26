use super::{RenderTrack, BLOCK_FRAMES};
use crate::{
    error::Result,
    stems::{
        dsp::detune::{Detune, Window},
        model::RATE,
        wave::{sample_value, StereoWave},
    },
};

/// Reads the audio of a track in consecutive blocks, at the pitch its controls ask for.
pub(super) struct Input {
    wave: StereoWave,
    detune: Option<Detune>,
}

impl Input {
    pub(super) fn open(track: &RenderTrack, frames: u64, first: u64) -> Result<Self> {
        let mut wave = StereoWave::open_project(track.path, frames)?;
        wave.seek(first)?;
        let detune = track
            .controls
            .and_then(|track| Detune::new(track.detune_cents, f64::from(RATE)));
        Ok(Self { wave, detune })
    }

    /// Fill the block with the frames from `first` on.
    pub(super) fn read(&mut self, first: u64, block: &mut [[f64; 2]]) -> Result<()> {
        let Some(detune) = &mut self.detune else {
            return decode(&mut self.wave, block);
        };
        let margin = detune.margin();
        let start = first.saturating_sub(margin as u64);
        let mut frames = vec![[0.0; 2]; (first - start) as usize + block.len() + margin];
        self.wave.seek(start)?;
        decode(&mut self.wave, &mut frames)?;
        let source = Window {
            first: start as i64,
            frames,
        };
        for (pair, frame) in block.iter_mut().zip(first..) {
            *pair = detune.process(&source, frame);
        }
        Ok(())
    }
}

/// Continue reading the file. After its last frame follows silence.
fn decode(wave: &mut StereoWave, frames: &mut [[f64; 2]]) -> Result<()> {
    let mut bytes = [0u8; BLOCK_FRAMES * 8];
    for block in frames.chunks_mut(BLOCK_FRAMES) {
        let bytes = &mut bytes[..block.len() * 8];
        wave.read(bytes)?;
        for (pair, sample) in block.iter_mut().zip(bytes.as_chunks::<8>().0) {
            *pair = [
                f64::from(sample_value(&sample[..4])?),
                f64::from(sample_value(&sample[4..])?),
            ];
        }
    }
    Ok(())
}
