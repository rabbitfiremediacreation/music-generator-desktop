//! The hits of the whole song, shaped by the listener on top of the preset.
use super::{amounts, change, crest, hits, RATE};
use crate::{
    mastering::{
        curve::Curve,
        plan,
        tests::{read, write, Studio},
        Amount, DynamicEq, DynamicEqBand, LoudnessTarget, Maximizer, Options, OwnCurve, Preset,
        Transients,
    },
    stems::wave::WaveFormat,
};

fn shaping(attack: f64, sustain: f64) -> Options {
    Options {
        transients: amounts(attack, sustain),
        ..Options::default()
    }
}

#[test]
fn neutral_hits_leave_every_preset_as_it_was() {
    for preset in [
        Preset::Balanced,
        Preset::Punchy,
        Preset::Warm,
        Preset::Clear,
    ] {
        for value in [9.0, 12.0, 13.5, 16.0] {
            let options = Options {
                preset,
                ..Options::default()
            };
            let before = preset.target().impact.propose(&crest(value));
            assert_eq!(plan::hits(&crest(value), options), before, "{preset:?}");
        }
    }
}

#[test]
fn the_listener_adds_to_what_the_preset_does() {
    let hits = |preset, value| {
        let options = Options {
            preset,
            ..shaping(1.5, -2.0)
        };
        plan::hits(&crest(value), options)
    };
    assert_eq!(hits(Preset::Balanced, 10.0), amounts(1.5, -2.0));
    assert_eq!(hits(Preset::Punchy, 10.0), amounts(3.0, -2.0));
    assert_eq!(hits(Preset::Warm, 16.0), amounts(0.0, -2.0));
}

#[test]
fn a_harder_attack_and_a_shorter_sustain_set_the_hits_apart() {
    let (hit, tail) = change(amounts(4.0, -6.0));
    assert!(hit > 2.0 && tail < -2.0, "{hit} {tail}");
}

#[test]
fn the_song_shares_the_limits_of_the_drums() {
    for (attack, sustain) in [(4.0, -6.0), (-6.0, 4.0), (0.0, 0.0)] {
        assert!(shaping(attack, sustain).valid(), "{attack} {sustain}");
    }
    for (attack, sustain) in [(4.1, 0.0), (-6.1, 0.0), (0.0, 4.1), (0.0, f64::NAN)] {
        assert!(!shaping(attack, sustain).valid(), "{attack} {sustain}");
    }
}

#[test]
fn options_from_before_load_neutral_and_neutral_ones_keep_their_form() {
    let stored = r#"{"tracks":true}"#;
    let options: Options = serde_json::from_str(stored).unwrap();
    assert_eq!(options.transients, Transients::NEUTRAL);
    assert!(!serde_json::to_string(&options)
        .unwrap()
        .contains("transients"));
    let shaped = serde_json::to_value(shaping(4.0, -1.0)).unwrap();
    assert_eq!(serde_json::from_value::<Options>(shaped).unwrap(), {
        shaping(4.0, -1.0)
    });
}

/// Hits at full scale with everything else under "Advanced", a wide reference and every way to
/// limit peaks.
#[test]
fn the_strongest_hits_stay_below_the_peak_limit() {
    let studio = Studio::new();
    let song = hits(4.0)
        .into_iter()
        .map(|[left, right]| [left * 3.0, right * 2.0])
        .collect();
    write(&studio.source(), WaveFormat::Float32, RATE as u32, 2, &song);
    let band = DynamicEqBand {
        frequency: 3_000.0,
        q: 1.0,
        threshold: -20.0,
        reduction: 6.0,
    };
    for (loudness, limit) in [(LoudnessTarget::Preset, -1.0), (LoudnessTarget::Loud, -2.0)] {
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
                exciter: Some(Amount(100)),
                dynamic_eq: DynamicEq {
                    song: [band].into_iter().collect(),
                    ..DynamicEq::OFF
                },
                curve: Some(OwnCurve {
                    id: uuid::Uuid::nil(),
                    levels: Curve::from_fn(|_| Some(0.0)),
                    side: Some(-3.0),
                }),
                ..shaping(4.0, -6.0)
            };
            let (measured, target) = studio.master_with(None, options);
            let peak = measured.after.true_peak;
            assert!(peak <= limit, "{loudness:?} {maximizer:?}: {peak}");
            assert_eq!(read(&target).len(), song.len());
        }
    }
}
