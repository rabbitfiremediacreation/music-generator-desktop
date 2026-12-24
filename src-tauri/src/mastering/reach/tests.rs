use super::*;

/// A limiter that loses two thirds of every decibel above -12 LUFS.
fn squashed(gain: f64) -> Result<Profile> {
    let unlimited = -20.0 + gain;
    Ok(loud(
        unlimited.min(-12.0) + (unlimited + 12.0).max(0.0) / 3.0,
    ))
}

fn loud(loudness: f64) -> Profile {
    Profile {
        loudness: Some(loudness),
        ..Profile::default()
    }
}

/// Every gain the search tries, with its result.
fn traced(
    (target, loudness, most): (f64, f64, f64),
    curve: impl Fn(f64) -> Option<f64>,
) -> (Reached, Vec<f64>) {
    let mut passes = Vec::new();
    let reached = reach(target, loudness, most, |gain| {
        passes.push(gain);
        Ok(Profile {
            loudness: curve(gain),
            ..Profile::default()
        })
    })
    .unwrap();
    assert_eq!(reached.tries, passes.len() as u64);
    assert_eq!(passes.last(), Some(&reached.gain));
    (reached, passes)
}

/// Gains to a hundredth of a decibel, so that sequences compare without rounding noise.
fn rounded(passes: &[f64]) -> Vec<f64> {
    passes
        .iter()
        .map(|gain| (gain * 100.0).round() / 100.0)
        .collect()
}

#[test]
fn a_squashing_limiter_still_reaches_the_target() {
    let (reached, passes) = traced((-9.0, -20.0, 30.0), |gain| squashed(gain).unwrap().loudness);
    assert_eq!(
        rounded(&passes),
        [11.0, 15.0, 17.0],
        "first slope, then measured"
    );
    assert!((reached.profile.loudness.unwrap() + 9.0).abs() <= TOLERANCE);
}

#[test]
fn a_quiet_target_needs_one_try_and_gain_has_a_limit() {
    assert_eq!(reach(-16.0, -20.0, 30.0, squashed).unwrap().tries, 1);
    let lacking = reach(-9.0, -20.0, 10.0, squashed).unwrap();
    assert_eq!(lacking.gain, 10.0);
    assert!(lacking.tries < TRIES);
}

#[test]
fn a_limiter_that_gets_quieter_again_replays_its_closest_try() {
    let peaked = |gain: f64| Some(-9.0 - (gain - 8.0).abs());
    let (reached, passes) = traced((-6.0, -20.0, 30.0), peaked);
    assert_eq!(passes, [14.0, 30.0, 14.0], "up to the gain limit and back");
    assert_eq!(reached.profile.loudness, Some(-15.0));
}

/// Nearly flat for a long way, then steep: a single impulse that the limiter holds down until
/// the quiet rest of the song finally carries the loudness.
fn knee(gain: f64) -> Option<f64> {
    let quiet = -60.0 + gain;
    Some(if quiet < -20.0 {
        -20.0 + 0.02 * (quiet + 20.0)
    } else {
        quiet
    })
}

#[test]
fn a_flat_stretch_and_an_overshoot_are_bracketed_until_the_target_is_hit() {
    let (reached, passes) = traced((-9.0, -20.0, 80.0), knee);
    assert_eq!(
        rounded(&passes),
        [11.0, 34.16, 80.0, 46.86, 51.0],
        "flat, overshoot, then bracketed"
    );
    let loudness = reached.profile.loudness.unwrap();
    assert!(
        (loudness + 9.0).abs() <= TOLERANCE,
        "{passes:?} -> {loudness}"
    );
}

/// Measured on a quiet tone with a loud stretch of 10 ms: flat, then quieter while the release
/// of the limiter ducks the tone, then steep.
fn dip(gain: f64) -> Option<f64> {
    const POINTS: [(f64, f64); 8] = [
        (3.6, -17.47),
        (10.6, -17.45),
        (23.4, -17.41),
        (33.4, -22.03),
        (43.9, -15.73),
        (45.9, -13.99),
        (54.3, -6.0),
        (70.8, -1.29),
    ];
    let after = POINTS.iter().position(|(at, _)| *at > gain)?.max(1);
    let ((from, low), (to, high)) = (POINTS[after - 1], POINTS[after]);
    Some(low + (gain - from) / (to - from) * (high - low))
}

#[test]
fn a_bracketed_target_gets_more_tries_than_an_open_one() {
    let (reached, passes) = traced((-14.0, -17.6, 70.0), dip);
    assert_eq!(
        rounded(&passes),
        [3.6, 10.54, 70.0, 23.42, 33.43, 53.99, 43.91, 45.75]
    );
    assert!(passes.len() > SEARCH);
    let loudness = reached.profile.loudness.unwrap();
    assert!(
        (loudness + 14.0).abs() <= TOLERANCE,
        "{passes:?} -> {loudness}"
    );
}

#[test]
fn unmeasurable_tries_count_as_too_quiet_and_are_never_chosen() {
    let gated = |gain: f64| (gain >= 35.0).then_some(-50.0 + gain);
    let (reached, passes) = traced((-9.0, -40.0, 60.0), gated);
    assert!(passes[0] < 35.0, "{passes:?}");
    let loudness = reached.profile.loudness.unwrap();
    assert!(
        (loudness + 9.0).abs() <= TOLERANCE,
        "{passes:?} -> {loudness}"
    );
    let (silent, _) = traced((-9.0, -40.0, 60.0), |_| None);
    assert_eq!(silent.profile.loudness, None);
}
