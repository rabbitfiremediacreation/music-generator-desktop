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
fn a_limiter_that_gets_quieter_again_leaves_its_closest_try() {
    let peaked = |gain: f64| Some(-9.0 - (gain - 8.0).abs());
    let (reached, passes) = traced((-6.0, -60.0, 30.0), peaked);
    assert!(reached.tries <= TRIES);
    let best = passes.iter().filter_map(|gain| peaked(*gain));
    assert_eq!(reached.profile.loudness, best.reduce(f64::max));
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
    let (reached, passes) = traced((-9.0, -60.0, 80.0), knee);
    let loudness = reached.profile.loudness.unwrap();
    assert!(
        (loudness + 9.0).abs() <= TOLERANCE,
        "{passes:?} -> {loudness}"
    );
    assert!(
        passes.iter().all(|gain| (0.0..=80.0).contains(gain)),
        "{passes:?}"
    );
}

#[test]
fn unmeasurable_tries_count_as_too_quiet_and_are_never_chosen() {
    let gated = |gain: f64| (gain >= 35.0).then(|| -50.0 + gain);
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
