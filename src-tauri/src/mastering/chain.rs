//! Streaming stages with a fixed delay and the pass that removes this delay again.
use super::audio::{Block, Source, BLOCK};
use crate::{
    error::{Error, Result},
    signal::biquad::Biquad,
};
use std::path::Path;
use tokio_util::sync::CancellationToken;

/// One processing step that replaces every frame with its result from `latency` frames ago.
pub(super) trait Stage {
    fn latency(&self) -> usize {
        0
    }
    fn process(&mut self, block: &mut Block);
}

impl Stage for Biquad {
    fn process(&mut self, block: &mut Block) {
        block
            .iter_mut()
            .for_each(|pair| Biquad::process(self, pair));
    }
}

/// A file seen through a chain of stages, with the same length and start as the file itself.
pub(super) struct Pass<'a> {
    source: Source,
    stages: Vec<Box<dyn Stage>>,
    input: Block,
    ready: Block,
    skip: usize,
    remaining: u64,
    cancel: &'a CancellationToken,
}

impl<'a> Pass<'a> {
    pub fn open(
        path: &Path,
        stages: Vec<Box<dyn Stage>>,
        cancel: &'a CancellationToken,
    ) -> Result<Self> {
        let source = Source::open(path)?;
        Ok(Self {
            skip: stages.iter().map(|stage| stage.latency()).sum(),
            remaining: source.frames,
            source,
            stages,
            input: Block::new(),
            ready: Block::new(),
            cancel,
        })
    }

    /// Replace the block with the next `BLOCK` processed frames, or with fewer at the end.
    pub fn read(&mut self, block: &mut Block) -> Result<()> {
        let wanted = self.remaining.min(BLOCK as u64) as usize;
        while self.ready.len() < wanted {
            self.advance()?;
        }
        block.clear();
        block.extend(self.ready.drain(..wanted));
        self.remaining -= wanted as u64;
        Ok(())
    }

    /// Process the next frames of the file, or silence behind its end, and drop the delay.
    fn advance(&mut self) -> Result<()> {
        if self.cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        self.source.read(&mut self.input)?;
        if self.input.is_empty() {
            self.input.resize(BLOCK, [0.0; 2]);
        }
        for stage in &mut self.stages {
            stage.process(&mut self.input);
        }
        let skipped = self.skip.min(self.input.len());
        self.skip -= skipped;
        self.ready.extend(self.input.drain(..).skip(skipped));
        Ok(())
    }
}
