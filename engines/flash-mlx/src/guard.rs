//! Keeps a music stage from running away on one repeated token.

use crate::sampling::Sampling;

/// Longest run of one token with and without a repetition penalty at work.
const PENALIZED_RUN: usize = 16;
const FREE_RUN: usize = 250;

/// Holds back the trailing run of one token until another follows, and trips once the run is
/// too long. What it held back was never passed on, so the stage can go on from before the run.
pub struct RepeatGuard {
    limit: usize,
    held: Vec<u32>,
    released: usize,
    tripped: bool,
}

impl RepeatGuard {
    /// `released` is the number of tokens the stage has already passed on.
    pub fn new(sampling: &Sampling, released: usize) -> Self {
        let limit = match sampling.penalizes() && sampling.window > 0 {
            true => PENALIZED_RUN,
            false => FREE_RUN,
        };
        Self {
            limit,
            held: Vec::new(),
            released,
            tripped: false,
        }
    }

    pub fn tripped(&self) -> bool {
        self.tripped
    }

    /// Take new tokens and return the ones that are safe to pass on.
    pub fn accept(&mut self, tokens: &[u32]) -> Vec<u32> {
        let mut release = Vec::new();
        for token in tokens {
            if self.tripped {
                break;
            }
            if self.held.last().is_some_and(|held| held != token) {
                release.append(&mut self.held);
            }
            self.held.push(*token);
            self.tripped = self.held.len() >= self.limit;
        }
        self.released += release.len();
        release
    }

    /// The stage ended by itself: the run it ended on is music like any other.
    pub fn flush(&mut self) -> Vec<u32> {
        self.released += self.held.len();
        std::mem::take(&mut self.held)
    }

    /// Cut `written` back to what was passed on. Returns the run's token and length.
    pub fn rewind(&self, written: &mut Vec<u32>) -> (u32, usize) {
        written.truncate(self.released);
        (
            self.held.last().copied().unwrap_or_default(),
            self.held.len(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sampling::MUSIC;

    #[test]
    fn a_run_is_held_until_another_token_follows() {
        let mut guard = RepeatGuard::new(&MUSIC, 0);
        assert_eq!(guard.accept(&[1, 2, 2]), [1]);
        assert_eq!(guard.accept(&[2, 3]), [2, 2, 2]);
        assert_eq!(guard.flush(), [3]);
        assert!(!guard.tripped());
    }

    #[test]
    fn a_long_run_trips_and_is_cut_from_the_stage() {
        let mut guard = RepeatGuard::new(&MUSIC, 2);
        let mut written = vec![8, 9, 1];
        assert!(guard.accept(&[1]).is_empty());
        let run = vec![7; PENALIZED_RUN + 3];
        written.extend(&run);
        assert_eq!(guard.accept(&run), [1]);
        assert!(guard.tripped());
        assert_eq!(guard.rewind(&mut written), (7, PENALIZED_RUN));
        assert_eq!(written, [8, 9, 1]);
    }
}
