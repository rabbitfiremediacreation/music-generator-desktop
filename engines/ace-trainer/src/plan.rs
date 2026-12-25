//! How the steps of a request become the epochs of `ace-train`.
use crate::request::Options;

/// The limit of `ace-train`.
const MOST_EPOCHS: u32 = 2000;

/// `ace-train` counts whole passes over its songs and only ends after the last one. It can pause
/// exactly after a step, but only if another one would follow. The passes therefore always go
/// beyond the last step, and a pause ends the training there.
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    /// How often a pass contains every song.
    pub repeats: u32,
    pub epochs: u32,
}

impl Plan {
    pub fn new(songs: u32, options: &Options) -> Self {
        let steps_per_epoch = |repeats: u32| (songs * repeats).div_ceil(options.batch_size);
        let epochs = |repeats| options.steps / steps_per_epoch(repeats) + 1;
        let repeats = (1..)
            .find(|repeats| epochs(*repeats) <= MOST_EPOCHS)
            .expect("longer passes need fewer epochs");
        Self {
            repeats,
            epochs: epochs(repeats),
        }
    }
}

/// The next step to save after the one that was reached.
pub fn next_checkpoint(reached: u32, options: &Options) -> u32 {
    let every = options.checkpoint_every;
    ((reached / every).saturating_add(1))
        .saturating_mul(every)
        .min(options.steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(steps: u32, batch_size: u32, checkpoint_every: u32) -> Options {
        Options {
            rank: 32,
            alpha: 64,
            steps,
            learning_rate: 1e-4,
            batch_size,
            seed: 42,
            checkpoint_every,
        }
    }

    #[test]
    fn another_step_always_follows_the_last_one() {
        for songs in [1, 2, 3, 12, 500] {
            for batch_size in [1, 4, 64] {
                for steps in [1, 11, 12, 13, 1500, 1_000_000] {
                    let plan = Plan::new(songs, &options(steps, batch_size, 50));
                    let possible = (songs * plan.repeats).div_ceil(batch_size) * plan.epochs;
                    assert!(possible > steps, "{songs} songs, {steps} steps: {plan:?}");
                    assert!(plan.epochs <= MOST_EPOCHS);
                }
            }
        }
    }

    #[test]
    fn songs_are_only_repeated_if_the_epochs_do_not_suffice() {
        let plan = |songs, steps| Plan::new(songs, &options(steps, 1, 50));
        assert_eq!(
            plan(12, 1500),
            Plan {
                repeats: 1,
                epochs: 126
            }
        );
        assert_eq!(
            plan(12, 1501),
            Plan {
                repeats: 1,
                epochs: 126
            }
        );
        assert_eq!(
            plan(1, 5000),
            Plan {
                repeats: 3,
                epochs: 1667
            }
        );
    }

    #[test]
    fn checkpoints_follow_the_request_and_end_with_the_last_step() {
        let options = options(100, 1, 30);
        let next = |reached| next_checkpoint(reached, &options);
        assert_eq!([0, 17, 30, 89, 90].map(next), [30, 30, 60, 90, 100]);
    }
}
