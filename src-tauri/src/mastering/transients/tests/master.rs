//! Shaped drums within a whole master: on the sample, only on the drums, below the ceiling.
use super::{amounts, hits, RATE};
use crate::{
    mastering::{
        maximizer::PEAK_DB,
        render::{measure, render},
        tests::{separate, write, Studio},
        track_plan::Role,
        track_tests::{assert_on_the_sample, neutral, only, options},
        LoudnessTarget, Maximizer, Options, Preset, TrackSettings,
    },
    stems::wave::WaveFormat,
};

fn shaping(attack: f64, sustain: f64) -> TrackSettings {
    TrackSettings {
        transients: amounts(attack, sustain),
        ..neutral()
    }
}

#[test]
fn shaped_drums_stay_on_the_sample() {
    let options = options(only(Role::Drums, shaping(4.0, -6.0)));
    assert_on_the_sample(&hits(3.0), Role::Drums, options);
}

#[test]
fn only_the_drums_shape_their_transients_within_the_limits() {
    assert!(options(only(Role::Drums, shaping(4.0, -6.0))).valid());
    assert!(!options(only(Role::Drums, shaping(4.5, 0.0))).valid());
    assert!(!options(only(Role::Drums, shaping(0.0, -7.0))).valid());
    for role in [Role::Vocals, Role::Bass, Role::Other] {
        assert!(!options(only(role, shaping(1.0, 0.0))).valid(), "{role:?}");
        assert!(options(only(role, shaping(0.0, 0.0))).valid(), "{role:?}");
    }
}

#[test]
fn settings_stored_before_transients_still_load_and_neutral_ones_stay_out() {
    let mut stored = serde_json::to_value(neutral()).unwrap();
    assert!(stored.get("transients").is_none());
    stored.as_object_mut().unwrap().remove("transients");
    let loaded: TrackSettings = serde_json::from_value(stored).unwrap();
    assert!(loaded.transients.is_neutral());
    let shaped = serde_json::to_value(shaping(2.0, -1.0)).unwrap();
    assert_eq!(shaped["transients"]["attack"], 2.0);
}

/// Hits at full scale, so that every loudness target has to limit them.
fn loud_hits() -> crate::mastering::audio::Block {
    hits(4.0)
        .into_iter()
        .map(|pair| pair.map(|sample| sample * 3.0))
        .collect()
}

#[test]
fn shaped_hits_stay_below_the_peak_limit_of_every_target() {
    let studio = Studio::new();
    let song = loud_hits();
    write(&studio.source(), WaveFormat::Float32, RATE as u32, 2, &song);
    let tracks = separate(&studio, "drums", &song);
    let target = studio.folder.path().join("master.wav");
    for loudness in [LoudnessTarget::Preset, LoudnessTarget::Loud] {
        for maximizer in [
            Maximizer::Off,
            Maximizer::Adaptive,
            Maximizer::Clip,
            Maximizer::Bands,
        ] {
            let options = Options {
                preset: Preset::Punchy,
                loudness,
                maximizer,
                ..options(only(Role::Drums, shaping(4.0, 0.0)))
            };
            let limit = loudness.level().map_or(PEAK_DB, |level| level.peak);
            render(
                &studio.source(),
                Some(&tracks),
                studio.folder.path(),
                &target,
                options,
                None,
                &studio.work,
            )
            .unwrap();
            let written = measure(&target, &studio.work).unwrap().true_peak;
            assert!(written <= limit, "{loudness:?} {maximizer:?}: {written}");
        }
    }
}
