use super::{found::Effects, host::Insert, *};
use crate::{
    db::Database,
    mastering::{
        preview,
        tests::{read, write, Studio, RATE},
        track_tests::sines,
        LoudnessTarget, Way,
    },
    stems::wave::WaveFormat,
    types::Settings,
};
use serde_json::json;
use std::{path::Path, sync::Mutex};
use vst3_host_client::{Broken, Found, Problem};

mod real;

fn id(bundle: &str) -> PluginId {
    PluginId {
        bundle: bundle.into(),
        class_id: "AB".into(),
    }
}

fn effect(bundle: &str) -> Effect {
    Effect {
        id: id(bundle),
        name: "Tape".into(),
        vendor: "Maker".into(),
        state: Some(State("c3RhdGU=".into())),
    }
}

fn found(bundle: &str) -> vst3_host_client::Effect {
    vst3_host_client::Effect {
        id: id(bundle),
        name: "Tape".into(),
        vendor: "Maker".into(),
        version: "1".into(),
    }
}

fn broken(bundle: &str) -> Broken {
    Broken {
        bundle: bundle.into(),
        problem: Problem::Hung,
        detail: String::new(),
    }
}

/// Lowers everything by 12 dB, counts like an effect and notes the timing it got.
fn quieter(starts: std::sync::Arc<Mutex<Vec<u64>>>) -> Insert {
    Insert::fake(move |input, output, timing, work| {
        assert_eq!(timing.tempo, 90.0);
        starts.lock().unwrap().push(timing.start);
        let audio: Vec<_> = read(input)
            .iter()
            .map(|pair| pair.map(|sample| sample * 0.25))
            .collect();
        write(output, WaveFormat::Float32, RATE, 2, &audio);
        work.advance(audio.len())
    })
}

#[test]
fn options_from_before_effects_still_load_and_an_effect_lies_next_to_them() {
    let stored = json!(Options::default());
    let recipe: Recipe = serde_json::from_value(stored.clone()).unwrap();
    assert_eq!(recipe, Options::default().into());
    assert_eq!(json!(recipe), stored);
    let recipe = Recipe {
        effect: Some(effect("/a.vst3")),
        ..recipe
    };
    let stored = json!(recipe);
    assert_eq!(
        stored["effect"],
        json!({"bundle": "/a.vst3", "class_id": "AB", "name": "Tape", "vendor": "Maker", "state": "c3RhdGU="})
    );
    assert_eq!(serde_json::from_value::<Recipe>(stored).unwrap(), recipe);
}

#[test]
fn a_new_look_at_one_bundle_keeps_all_others() {
    let root = tempfile::tempdir().unwrap();
    assert!(!Effects::load(root.path()).searched);
    let first = Found {
        effects: vec![found("/a.vst3")],
        broken: vec![broken("/b.vst3"), broken("/c.vst3")],
    };
    Effects::replace(root.path(), first).unwrap();
    let again = Found {
        effects: vec![found("/b.vst3")],
        broken: Vec::new(),
    };
    Effects::update(root.path(), Path::new("/b.vst3"), again).unwrap();
    let all = Effects::load(root.path());
    assert!(all.searched && all.has(&id("/a.vst3")) && all.has(&id("/b.vst3")));
    assert_eq!(all.broken, [broken("/c.vst3")]);
}

#[test]
fn only_effects_from_a_search_run_and_only_with_the_switch() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let refused = |effect: &Effect| ensure_usable(&db, effect).unwrap_err().to_string();
    let offered = cfg!(all(target_os = "macos", target_arch = "aarch64"));
    let list = Found {
        effects: vec![found("/a.vst3")],
        broken: Vec::new(),
    };
    Effects::replace(root.path(), list).unwrap();
    let off = if offered {
        "effect_disabled"
    } else {
        "effect_unavailable"
    };
    assert_eq!(refused(&effect("/a.vst3")), off);
    db.save_settings(&Settings {
        labs_vst3: true,
        ..Settings::default()
    })
    .unwrap();
    if offered {
        assert_eq!(refused(&effect("/b.vst3")), "effect_missing");
        ensure_usable(&db, &effect("/a.vst3")).unwrap();
    } else {
        assert_eq!(refused(&effect("/a.vst3")), off);
    }
}

#[test]
fn an_effect_comes_before_the_loudness_which_still_reaches_its_target() {
    let studio = Studio::new();
    let song = sines(4.0, &[(200.0, 0.2), (3_000.0, 0.05)]);
    write(&studio.source(), WaveFormat::Float32, RATE, 2, &song);
    let options = Options {
        loudness: LoudnessTarget::Streaming,
        ..Options::default()
    };
    let starts = std::sync::Arc::default();
    let insert = quieter(std::sync::Arc::clone(&starts));
    let master = |insert: Option<&Insert>| {
        let target = studio.folder.path().join("master.wav");
        let work = crate::mastering::work::Work::new(Default::default());
        let measured = crate::mastering::render::render(
            &studio.source(),
            None,
            studio.folder.path(),
            &target,
            options,
            insert,
            &work,
        );
        assert_eq!(work.remaining(), 0);
        measured.unwrap().outcome(options, Way::Stereo)
    };
    let (plain, quieter) = (master(None), master(Some(&insert)));
    assert_eq!(*starts.lock().unwrap(), [0]);
    assert_eq!(
        (plain.effect, quieter.effect),
        (None, Some("Fake".to_owned()))
    );
    for loudness in [plain.loudness_after, quieter.loudness_after] {
        assert!((loudness.unwrap() + 14.0).abs() < 0.5, "{loudness:?}");
    }
}

#[test]
fn the_window_plays_what_the_effect_gets_in_the_master() {
    let studio = Studio::new();
    let mut song = sines(27.0, &[(200.0, 0.05)]);
    // Loud from the seventh second on, so the passage begins there.
    for pair in &mut song[6 * RATE as usize..26 * RATE as usize] {
        *pair = pair.map(|sample| sample * 4.0);
    }
    write(&studio.source(), WaveFormat::Float32, RATE, 2, &song);
    let options = Options::default();
    let shaped = std::sync::Arc::new(Mutex::new(Vec::new()));
    let kept = std::sync::Arc::clone(&shaped);
    let insert = Insert::fake(move |input, output, _, work| {
        *kept.lock().unwrap() = read(input);
        std::fs::copy(input, output)?;
        work.advance(27 * RATE as usize)
    });
    crate::mastering::render::render(
        &studio.source(),
        None,
        studio.folder.path(),
        &studio.folder.path().join("master.wav"),
        options,
        Some(&insert),
        &studio.work,
    )
    .unwrap();
    let (excerpt, start) = preview::before_effect(
        &studio.source(),
        None,
        studio.folder.path(),
        options,
        &studio.work,
    )
    .unwrap();
    assert_eq!(start, 6 * u64::from(RATE));
    let (excerpt, shaped) = (read(&excerpt), shaped.lock().unwrap());
    assert_eq!(excerpt.len(), 20 * RATE as usize);
    let same = excerpt.iter().zip(&shaped[start as usize..]);
    let largest = same
        .map(|(heard, mastered)| (heard[0] - mastered[0]).abs())
        .fold(0.0, f64::max);
    assert!(largest < 1e-6, "{largest}");
}
