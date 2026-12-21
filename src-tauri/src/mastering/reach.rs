//! Finds the gain at which a limited master reaches a loudness target.
use super::profile::Profile;
use crate::error::Result;

/// The most passes that search for the gain.
const SEARCH: usize = 4;
/// The most limited passes of one target: the search and one more for its closest try.
pub(super) const TRIES: u64 = SEARCH as u64 + 1;
/// A try this close to the target in LU is a hit.
const TOLERANCE: f64 = 0.25;
/// Smaller corrections in decibels change nothing audible.
const LEAST_STEP: f64 = 0.05;
/// How much loudness the first correction expects per decibel of gain. Raising a master to a
/// target usually makes the limiter work, so loudness grows more slowly than the gain.
const FIRST_SLOPE: f64 = 0.5;
/// The flattest slope a correction assumes, so that a saturated limiter cannot send it far off.
const LEAST_SLOPE: f64 = 0.05;

/// The written try with its gain in decibels and the number of passes it took.
pub(super) struct Reached {
    pub gain: f64,
    pub profile: Profile,
    pub tries: u64,
}

/// Run `limit` with ever better gains in decibels until its result is within the tolerance of
/// `target`, and leave the closest try written. `loudness` is the level before any gain, and no
/// try applies more than `most`. The first try assumes that nothing is limited. Silence keeps it.
pub(super) fn reach(
    target: f64,
    loudness: f64,
    most: f64,
    mut limit: impl FnMut(f64) -> Result<Profile>,
) -> Result<Reached> {
    let mut gain = (target - loudness).min(most);
    let mut tries = Vec::new();
    loop {
        let profile = limit(gain)?;
        let reached = profile.loudness.unwrap_or(target);
        tries.push((gain, reached));
        let next = correct(target, &tries)
            .map(|next| next.min(most))
            .filter(|next| {
                (reached - target).abs() > TOLERANCE && (next - gain).abs() >= LEAST_STEP
            });
        let closest = closest(target, &tries);
        match next {
            Some(next) if tries.len() < SEARCH => gain = next,
            _ if closest == gain => {
                return Ok(Reached {
                    gain,
                    profile,
                    tries: tries.len() as u64,
                })
            }
            _ => {
                return Ok(Reached {
                    gain: closest,
                    profile: limit(closest)?,
                    tries: tries.len() as u64 + 1,
                })
            }
        }
    }
}

/// The gain for the next try from the last two tries, each as gain and loudness. Loudness grows
/// more slowly than the gain the harder the limiter works, so the step follows the slope between
/// both. None once more gain no longer makes the master louder.
fn correct(target: f64, tries: &[(f64, f64)]) -> Option<f64> {
    let &(gain, reached) = tries.last()?;
    let slope = match tries {
        [.., (before, loudness), _] => (reached - loudness) / (gain - before),
        _ => FIRST_SLOPE,
    };
    (slope > 0.0).then(|| gain + (target - reached) / slope.clamp(LEAST_SLOPE, 1.0))
}

/// The gain of the try that came closest to the target.
fn closest(target: f64, tries: &[(f64, f64)]) -> f64 {
    tries
        .iter()
        .min_by(|a, b| (a.1 - target).abs().total_cmp(&(b.1 - target).abs()))
        .map_or(0.0, |(gain, _)| *gain)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A limiter that loses two thirds of every decibel above -12 LUFS.
    fn squashed(gain: f64) -> Result<Profile> {
        let unlimited = -20.0 + gain;
        let loudness = unlimited.min(-12.0) + (unlimited + 12.0).max(0.0) / 3.0;
        Ok(Profile {
            loudness: Some(loudness),
            ..Profile::default()
        })
    }

    #[test]
    fn a_squashing_limiter_still_reaches_the_target() {
        let reached = reach(-9.0, -20.0, 30.0, squashed).unwrap();
        assert!((reached.profile.loudness.unwrap() + 9.0).abs() <= TOLERANCE);
        assert!(reached.tries <= 3, "{}", reached.tries);
    }

    #[test]
    fn a_quiet_target_needs_one_try_and_gain_has_a_limit() {
        assert_eq!(reach(-16.0, -20.0, 30.0, squashed).unwrap().tries, 1);
        let lacking = reach(-9.0, -20.0, 10.0, squashed).unwrap();
        assert_eq!(lacking.gain, 10.0);
        assert!(lacking.tries < TRIES);
    }

    #[test]
    fn a_limiter_that_gets_quieter_again_leaves_its_loudest_try() {
        let peaked = |gain: f64| {
            Ok(Profile {
                loudness: Some(-12.0 + 3.0 - (gain - 8.0).abs()),
                ..Profile::default()
            })
        };
        let mut passes = Vec::new();
        let reached = reach(-6.0, -18.0, 30.0, |gain| {
            passes.push(gain);
            peaked(gain)
        })
        .unwrap();
        assert_eq!(
            reached.profile.loudness,
            peaked(reached.gain).unwrap().loudness
        );
        assert_eq!(passes.last(), Some(&reached.gain));
        assert_eq!(reached.tries, passes.len() as u64);
        assert!(reached.tries <= TRIES);
        let best = passes
            .iter()
            .map(|gain| peaked(*gain).unwrap().loudness.unwrap());
        assert_eq!(reached.profile.loudness, best.reduce(f64::max));
    }
}
