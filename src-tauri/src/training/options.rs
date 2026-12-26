//! How long and how strongly an adapter is trained.
use super::trainer::Trainer;
use serde::{Deserialize, Serialize};

const SEED: u32 = 42;
/// Checkpoints split a training into this many parts, as long as that stays within the limits.
const PARTS: u32 = 5;
const NARROWEST_PART: u32 = 50;
const WIDEST_PART: u32 = 500;

/// The `options` of a training request.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub rank: u32,
    pub alpha: u32,
    pub steps: u32,
    pub learning_rate: f64,
    pub batch_size: u32,
    pub seed: u32,
    pub checkpoint_every: u32,
}

impl Options {
    /// Whether every trainer accepts these values.
    pub(super) fn valid(&self) -> bool {
        (1..=256).contains(&self.rank)
            && (1..=1024).contains(&self.alpha)
            && (1..=1_000_000).contains(&self.steps)
            && self.learning_rate > 0.0
            && self.learning_rate < 1.0
            && (1..=64).contains(&self.batch_size)
            && (1..=1_000_000).contains(&self.checkpoint_every)
    }

    /// How many checkpoints are still to come after `completed` steps, including one for a stop.
    pub(super) fn checkpoints_after(&self, completed: u32) -> u32 {
        let steps = self.steps.saturating_sub(completed);
        steps.div_ceil(self.checkpoint_every.max(1)) + 1
    }
}

/// The choice that replaces the raw options for most people.
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Length {
    Short,
    Normal,
    Long,
}

impl Length {
    pub(super) const ALL: [Self; 3] = [Self::Short, Self::Normal, Self::Long];

    /// Every clip is trained this often, within limits for very small and very large datasets.
    /// The limits differ, so the three choices never mean the same number of steps.
    fn steps(self, clips: u32) -> u32 {
        let (passes, fewest, most) = match self {
            Self::Short => (25, 100, 1_000),
            Self::Normal => (50, 250, 2_500),
            Self::Long => (100, 500, 5_000),
        };
        clips.saturating_mul(passes).clamp(fewest, most)
    }

    pub(super) fn options(self, trainer: &Trainer, clips: u32) -> Options {
        let steps = self.steps(clips);
        Options {
            rank: trainer.rank,
            alpha: trainer.alpha,
            steps,
            learning_rate: trainer.learning_rate,
            batch_size: 1,
            seed: SEED,
            checkpoint_every: (steps / PARTS).clamp(NARROWEST_PART, WIDEST_PART),
        }
    }
}
