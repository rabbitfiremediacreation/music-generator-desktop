//! What a training needs to know about the computer it runs on.
use super::trainer::{self, Installation, Trainer};
use crate::{error::Result, hardware};
use std::path::Path;

/// Tests replace it to run a small stand-in for a trainer and to run out of space.
pub(crate) trait Computer: Send + Sync {
    fn installation(&self, trainer: &Trainer) -> Option<Installation>;
    fn memory(&self) -> u64;
    fn free_space(&self, folder: &Path) -> Result<u64>;
}

pub(crate) struct ThisComputer;

impl Computer for ThisComputer {
    fn installation(&self, trainer: &Trainer) -> Option<Installation> {
        trainer::locate(trainer)
    }

    fn memory(&self) -> u64 {
        hardware::inspect().ram_bytes
    }

    fn free_space(&self, folder: &Path) -> Result<u64> {
        Ok(fs2::available_space(folder)?)
    }
}
