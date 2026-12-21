//! Finds the gain at which a limited master reaches a loudness target.
use super::profile::Profile;
use crate::error::Result;

#[cfg(test)]
mod tests;

/// The most passes that search for the gain before the target is bracketed.
const SEARCH: usize = 7;
/// The most passes that search for the gain once a try below and one above bracket the target.
const BRACKETED: usize = 10;
/// The most limited passes of one target: the search and one more for its closest try.
pub(super) const TRIES: u64 = BRACKETED as u64 + 1;
/// A try this close to the target in LU is a hit.
const TOLERANCE: f64 = 0.25;
/// Gains closer than this in decibels to an earlier try change nothing audible.
const LEAST_STEP: f64 = 0.05;
/// How much loudness the first step up expects per decibel of gain. Raising a master to a
/// target usually makes the limiter work, so loudness grows more slowly than the gain.
const FIRST_SLOPE: f64 = 0.5;
/// The flattest slope a step outside the bracket assumes, so that it cannot run off.
const LEAST_SLOPE: f64 = 0.05;

/// The written try with its gain in decibels and the number of passes it took.
pub(super) struct Reached {
    pub gain: f64,
    pub profile: Profile,
    pub tries: u64,
}

/// A finished try. Loudness is missing where it could not be measured.
#[derive(Clone, Copy)]
struct Try {
    gain: f64,
    loudness: Option<f64>,
}

/// Run `limit` with ever better gains in decibels until its result is within the tolerance of
/// `target`, and leave the closest measured try written. `loudness` is the level before any gain,
/// and no try applies more than `most`. The first try assumes that nothing is limited. The search
/// gives up after `SEARCH` tries, or after `BRACKETED` once it has the target between two tries.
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
        let measured = profile.loudness.filter(|loudness| loudness.is_finite());
        tries.push(Try {
            gain,
            loudness: measured,
        });
        let hit = measured.is_some_and(|loudness| (loudness - target).abs() <= TOLERANCE);
        let (low, high) = bracket(target, &tries);
        let budget = if low.is_some() && high.is_some() {
            BRACKETED
        } else {
            SEARCH
        };
        let next = next_gain(target, most, low, high, &tries).filter(|next| {
            tries
                .iter()
                .all(|done| (next - done.gain).abs() >= LEAST_STEP)
        });
        match next {
            Some(next) if !hit && tries.len() < budget => gain = next,
            _ => {
                let closest = closest(target, &tries).unwrap_or(gain);
                let redo = closest != gain;
                return Ok(Reached {
                    gain: closest,
                    profile: if redo { limit(closest)? } else { profile },
                    tries: tries.len() as u64 + u64::from(redo),
                });
            }
        }
    }
}

/// Loudness rises with the gain, so the quietest try that is too loud and the loudest try below
/// it that is not bracket the target. Tries that could not be measured count as too quiet.
fn bracket(target: f64, tries: &[Try]) -> (Option<Try>, Option<Try>) {
    let high = tries
        .iter()
        .filter(|done| too_loud(target, done))
        .min_by(|a, b| a.gain.total_cmp(&b.gain))
        .copied();
    let low = tries
        .iter()
        .filter(|done| !too_loud(target, done) && high.is_none_or(|high| done.gain < high.gain))
        .max_by(|a, b| a.gain.total_cmp(&b.gain))
        .copied();
    (low, high)
}

fn too_loud(target: f64, done: &Try) -> bool {
    done.loudness.is_some_and(|loudness| loudness > target)
}

/// The next gain to try. Inside the bracket the step interpolates; outside it, it follows the
/// slope of the nearest tries.
fn next_gain(
    target: f64,
    most: f64,
    low: Option<Try>,
    high: Option<Try>,
    tries: &[Try],
) -> Option<f64> {
    let stuck = match tries {
        [.., before, last] => {
            Some(too_loud(target, before)).filter(|side| *side == too_loud(target, last))
        }
        _ => None,
    };
    match (low, high) {
        (Some(low), Some(high)) => Some(inside(target, low, high, stuck)),
        (Some(low), None) => Some(upward(target, most, low, tries)),
        (None, Some(high)) => Some(downward(target, high, tries)),
        (None, None) => None,
    }
}

/// Interpolate between both ends of the bracket. When the last two tries moved the same end
/// (`stuck` tells whether both were too loud), the other end counts half as far from the target,
/// so that a curved loudness cannot hold the bracket open at one side. Halve the bracket where
/// interpolation is impossible or lands on an end.
fn inside(target: f64, low: Try, high: Try, stuck: Option<bool>) -> f64 {
    let width = high.gain - low.gain;
    let middle = low.gain + width / 2.0;
    let (Some(quiet), Some(loud)) = (low.loudness, high.loudness) else {
        return middle;
    };
    let (mut lacking, mut excess) = (target - quiet, loud - target);
    match stuck {
        Some(true) => lacking /= 2.0,
        Some(false) => excess /= 2.0,
        None => {}
    }
    let step = low.gain + lacking / (lacking + excess) * width;
    if (low.gain + LEAST_STEP..=high.gain - LEAST_STEP).contains(&step) {
        step
    } else {
        middle
    }
}

/// Raise the loudest try that is still too quiet, along the slope of the two loudest such tries.
/// Without a measurement it halves the way to the most gain.
fn upward(target: f64, most: f64, low: Try, tries: &[Try]) -> f64 {
    let Some(quiet) = low.loudness else {
        return low.gain + (most - low.gain) / 2.0;
    };
    let below = measured(tries, |done| done.gain <= low.gain);
    let slope = match below.as_slice() {
        [.., before, last] => slope(*before, *last),
        _ => FIRST_SLOPE,
    };
    (low.gain + (target - quiet) / slope).min(most)
}

/// Lower the quietest try that is still too loud, along the slope of the two quietest such tries.
fn downward(target: f64, high: Try, tries: &[Try]) -> f64 {
    let above = measured(tries, |done| done.gain >= high.gain);
    let slope = match above.as_slice() {
        [first, second, ..] => slope(*first, *second),
        _ => 1.0,
    };
    high.gain + (target - high.loudness.unwrap_or(target)) / slope
}

/// Gain and loudness of the measured tries on one side, sorted by gain.
fn measured(tries: &[Try], side: impl Fn(&Try) -> bool) -> Vec<(f64, f64)> {
    let mut points: Vec<(f64, f64)> = tries
        .iter()
        .filter(|done| side(done))
        .filter_map(|done| Some((done.gain, done.loudness?)))
        .collect();
    points.sort_by(|a, b| a.0.total_cmp(&b.0));
    points
}

/// Loudness per decibel of gain between two tries, within a range that keeps steps sensible.
fn slope((gain, loudness): (f64, f64), (later_gain, later_loudness): (f64, f64)) -> f64 {
    let slope = (later_loudness - loudness) / (later_gain - gain);
    if slope.is_finite() {
        slope.clamp(LEAST_SLOPE, 1.0)
    } else {
        FIRST_SLOPE
    }
}

/// The gain of the measured try that came closest to the target.
fn closest(target: f64, tries: &[Try]) -> Option<f64> {
    tries
        .iter()
        .filter_map(|done| Some((done.gain, (done.loudness? - target).abs())))
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(gain, _)| gain)
}
