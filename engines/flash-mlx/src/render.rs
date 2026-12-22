//! From music codes to audio: the diffusion transformer and the decoder, window by window as
//! the official runtime renders a song, or in one pass over the whole song.

use crate::{
    model::{
        decoder::{Decoder, SAMPLES_PER_FRAME},
        dit::{Condition, Dit, Overlap, Sampler, Stretch, LATENT_WIDTH},
        precision::DitPrecision,
    },
    timeline::{Timeline, Window, HOP, WINDOW},
};
use anyhow::{ensure, Result};
use mlx_rs::Array;
use std::path::Path;

/// One song's music with what the diffusion transformer needs to render it.
pub struct Take<'a> {
    pub music: &'a [u32],
    pub condition: &'a Condition,
    pub sampler: &'a Sampler,
    /// Frames each window renders again of the one before it.
    pub redo: usize,
}

/// Receives what a rendering produces.
pub trait Sink {
    /// Whether to stop. Asked after every diffusion step and every decoded chunk.
    fn cancelled(&self) -> bool;
    /// Diffusion steps done, of all the steps the music written so far needs.
    fn rendered(&mut self, done: usize, total: usize);
    /// Interleaved stereo samples that are final, in song order.
    fn audio(&mut self, samples: &[f32], timeline: &Timeline) -> Result<()>;
}

/// Ends a rendering the user stopped. What is already in the timeline stays.
#[derive(Debug)]
struct Interrupted;

impl std::fmt::Display for Interrupted {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("The rendering was stopped")
    }
}

impl std::error::Error for Interrupted {}

fn proceed(sink: &dyn Sink) -> Result<()> {
    ensure!(!sink.cancelled(), Interrupted);
    Ok(())
}

/// A stopped rendering is no failure.
fn unless_interrupted(result: Result<()>) -> Result<()> {
    match result {
        Err(error) if error.is::<Interrupted>() => Ok(()),
        result => result,
    }
}

pub struct Renderer {
    dit: Dit,
    decoder: Decoder,
}

/// Windows a song of `frames` takes.
fn windows(frames: usize) -> usize {
    1 + frames.saturating_sub(WINDOW).div_ceil(HOP)
}

impl Renderer {
    /// `models` is the folder of the official model files.
    pub fn open(models: &Path, precision: DitPrecision) -> Result<Self> {
        Ok(Self {
            dit: Dit::open(&models.join("dit"), precision)?,
            decoder: Decoder::open(&models.join("decoder"))?,
        })
    }

    /// Render every window the music allows. `closed` means that no more music follows, so
    /// the last window may be short and the audio held back for a next one is released.
    /// A stopped rendering ends early without an error.
    pub fn windows(
        &self,
        take: &Take,
        timeline: &mut Timeline,
        closed: bool,
        sink: &mut dyn Sink,
    ) -> Result<()> {
        unless_interrupted(self.every_window(take, timeline, closed, sink))
    }

    fn every_window(
        &self,
        take: &Take,
        timeline: &mut Timeline,
        closed: bool,
        sink: &mut dyn Sink,
    ) -> Result<()> {
        let steps = take.sampler.steps as usize;
        let total = windows(take.music.len()) * steps;
        while let Some(window) = timeline.next(take.music.len(), closed, take.redo) {
            proceed(sink)?;
            let before = (windows(window.end) - 1) * steps;
            let latent = self.window(take, timeline, &window, |step| {
                sink.rendered(before + step as usize, total);
                proceed(sink)
            })?;
            let audio = self
                .decoder
                .decode(&latent, timeline.decode_from(&window), || proceed(sink))?;
            mlx_rs::memory::clear_cache()?;
            let stable = timeline.accept(&window, latent.as_slice(), audio)?;
            sink.audio(&stable, timeline)?;
        }
        if closed && timeline.frames() == take.music.len() {
            let rest = timeline.finish()?;
            sink.audio(&rest, timeline)?;
        }
        Ok(())
    }

    fn window(
        &self,
        take: &Take,
        timeline: &Timeline,
        window: &Window,
        progress: impl FnMut(u32) -> Result<()>,
    ) -> Result<Array> {
        let known = timeline.overlap(window);
        let latents = Array::from_slice(known, &[window.overlap as i32, LATENT_WIDTH]);
        let overlap = (window.overlap > 0).then_some(Overlap {
            latents: &latents,
            redo: window.redo as i32,
        });
        let latent = self.dit.generate(
            &take.music[window.start..window.end],
            take.condition,
            take.sampler,
            Stretch::Window(overlap),
            progress,
        )?;
        mlx_rs::memory::clear_cache()?;
        Ok(latent)
    }

    /// Render the song in one pass, every frame in view of every other. A stopped rendering
    /// ends early without an error and leaves the timeline empty.
    pub fn whole(&self, take: &Take, timeline: &mut Timeline, sink: &mut dyn Sink) -> Result<()> {
        unless_interrupted(self.one_pass(take, timeline, sink))
    }

    fn one_pass(&self, take: &Take, timeline: &mut Timeline, sink: &mut dyn Sink) -> Result<()> {
        let steps = take.sampler.steps as usize;
        let latent = self.dit.generate(
            take.music,
            take.condition,
            take.sampler,
            Stretch::Whole,
            |step| {
                sink.rendered(step as usize, steps);
                proceed(sink)
            },
        )?;
        mlx_rs::memory::clear_cache()?;
        let audio = self.decoder.decode(&latent, 0, || proceed(sink))?;
        mlx_rs::memory::clear_cache()?;
        debug_assert_eq!(audio.len(), take.music.len() * SAMPLES_PER_FRAME * 2);
        timeline.complete(latent.as_slice());
        sink.audio(&audio, timeline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stopped_rendering_is_no_failure() {
        assert!(unless_interrupted(Err(Interrupted.into())).is_ok());
        assert!(unless_interrupted(Err(anyhow::anyhow!("broken"))).is_err());
    }

    #[test]
    fn a_song_needs_one_window_and_one_more_per_hop() {
        assert_eq!(
            [1, 768, 769, 1280, 1281, 1853].map(windows),
            [1, 1, 2, 2, 3, 4]
        );
    }
}
