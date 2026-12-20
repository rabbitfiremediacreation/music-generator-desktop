//! Streaming stages with a fixed delay and the pass that removes this delay again.
use super::{
    audio::{Block, Source, BLOCK},
    work::Work,
};
use crate::{error::Result, signal::biquad::Biquad};
use std::path::Path;

/// One processing step that replaces every frame with its result from `latency` frames ago.
pub(crate) trait Stage {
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

/// Stages in a row. The result starts with the first frame, without the delay of the stages.
#[derive(Default)]
pub(crate) struct Chain {
    stages: Vec<Box<dyn Stage>>,
    latency: usize,
    skip: usize,
}

impl Chain {
    pub fn new(stages: Vec<Box<dyn Stage>>) -> Self {
        let latency = stages.iter().map(|stage| stage.latency()).sum();
        Self {
            stages,
            latency,
            skip: latency,
        }
    }

    /// How many frames of silence the last frames need to get through.
    pub fn latency(&self) -> usize {
        self.latency
    }

    /// Process the block in place. It comes back shorter until the delay has passed.
    pub fn process(&mut self, block: &mut Block) {
        for stage in &mut self.stages {
            stage.process(block);
        }
        let skipped = self.skip.min(block.len());
        self.skip -= skipped;
        block.drain(..skipped);
    }
}

/// A file seen through a chain of stages, with the same length and start as the file itself.
pub(super) struct Pass<'a> {
    source: Source,
    chain: Chain,
    input: Block,
    ready: Block,
    remaining: u64,
    work: &'a Work,
}

impl<'a> Pass<'a> {
    pub fn open(path: &Path, stages: Vec<Box<dyn Stage>>, work: &'a Work) -> Result<Self> {
        let source = Source::open(path)?;
        Ok(Self {
            remaining: source.frames,
            source,
            chain: Chain::new(stages),
            input: Block::new(),
            ready: Block::new(),
            work,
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
        self.source.read(&mut self.input)?;
        self.work.advance(self.input.len())?;
        if self.input.is_empty() {
            self.input.resize(BLOCK, [0.0; 2]);
        }
        self.chain.process(&mut self.input);
        self.ready.append(&mut self.input);
        Ok(())
    }
}
