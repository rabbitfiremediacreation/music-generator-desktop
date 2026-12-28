//! The way of a track through the real host. Needs the app that
//! `scripts/desktop/test-vst3-mixer.mjs` builds around these tests.
use super::*;
use crate::mastering::effect::{
    render,
    tests::real::{chosen, search},
};

/// Send the vocals through `effect` as the mixer does.
fn through(studio: &Studio, effect: Effect) -> Result<TrackEffect> {
    let origin = Origin {
        source: "vocals".into(),
        effect,
    };
    let cancel = CancellationToken::new();
    apply(
        &studio.state,
        &studio.project,
        origin,
        &cancel,
        |effect, input, output, timing| render(effect, input, output, timing, &cancel, |_| {}),
    )
}

#[test]
#[ignore = "needs the host next to the app"]
fn a_track_goes_through_a_real_effect() {
    let studio = Studio::new();
    let effects = search(studio.root.path());
    let through = |name| through(&studio, chosen(&effects, name));
    let dry = studio.audio("vocals");
    let first = through("mda DubDelay").unwrap();
    let wet = studio.audio(&first.role);
    assert_eq!(wet.len(), dry.len());
    assert_ne!(wet, dry);
    let again = through("mda DubDelay").unwrap();
    assert_ne!(again.role, first.role);
    assert_eq!(
        studio.audio(&again.role),
        wet,
        "the same settings sound the same"
    );
    for (name, code) in [
        ("Crash", "effect_crashed"),
        ("No Numbers", "effect_processing"),
    ] {
        assert_eq!(through(name).unwrap_err().to_string(), code);
    }
    assert_eq!(
        studio.audio(&first.role),
        wet,
        "a failure keeps the result before"
    );
    assert_eq!(studio.audio("vocals"), dry);
    assert_eq!(studio.folders(), 2);
}
