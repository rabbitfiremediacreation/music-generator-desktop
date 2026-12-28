use super::*;
use crate::{
    flash::{options::Retake, retake::tests::store, service::Engine, PROVIDER},
    types::GenerateRequest,
};
use serde_json::json;

fn selection(synthesis: &str) -> Selection {
    Selection {
        provider: PROVIDER.into(),
        synthesis: synthesis.into(),
        language: String::new(),
    }
}

/// Queue a song for `synthesis`, going on from the stored song `source` if there is one.
fn queued(db: &Database, synthesis: &str, source: Option<&str>) -> Value {
    let request = GenerateRequest {
        model_selection: Some(selection(synthesis)),
        prompt: "Warm jazz".into(),
        instrumental: true,
        duration: 60.0,
        flash: source.map(|id| FlashOptions {
            retake: Some(Retake {
                song_id: id.into(),
                seconds: 10.0,
                extend: false,
            }),
            ..Default::default()
        }),
        ..Default::default()
    };
    let id = db.enqueue(&request).unwrap().remove(0);
    db.song(&id).unwrap().params
}

fn choose(db: &Database, precision: DitPrecision) {
    let patch = json!({"flash_dit_precision": precision});
    db.set_preferences(&serde_json::from_value(patch).unwrap())
        .unwrap();
}

#[test]
fn names_are_the_ones_that_are_saved_and_offered() {
    let catalog = crate::catalog::catalog();
    for bits in ["4bit", "8bit"] {
        let profile = catalog.profile(&selection(&format!("ace-music-flash-native-{bits}")));
        let settings = profile.unwrap().engine_settings.as_ref().unwrap();
        let names: Vec<_> = settings
            .dit_precision
            .iter()
            .map(|one| one.name())
            .collect();
        assert_eq!(json!(settings.dit_precision), json!(names));
        assert_eq!(names, ["BF16", "8-bit", "4-bit"]);
        assert!(settings.low_vram);
    }
}

#[test]
fn only_computers_short_of_memory_start_with_8_bit() {
    for (gib, preset) in [
        (16, DitPrecision::Bits8),
        (24, DitPrecision::Bf16),
        (64, DitPrecision::Bf16),
    ] {
        assert_eq!(DitPrecision::preset_for(gib << 30), preset, "{gib} GB");
    }
}

#[test]
fn a_song_without_a_precision_has_the_default_and_an_unknown_one_is_refused() {
    assert_eq!(DitPrecision::saved(&json!({})).unwrap(), DitPrecision::Bf16);
    let saved = |value: &str| DitPrecision::saved(&json!({KEY: value}));
    assert_eq!(saved("8-bit").unwrap(), DitPrecision::Bits8);
    assert!(saved("FP32").is_err());
}

#[test]
fn a_song_keeps_the_setting_it_was_queued_with() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let native = "ace-music-flash-native-4bit";
    assert_eq!(queued(&db, native, None)[KEY], "BF16");
    choose(&db, DitPrecision::Bits8);
    let song = queued(&db, native, None);
    choose(&db, DitPrecision::Bits4);
    assert_eq!(song[KEY], "8-bit");
    assert_eq!(queued(&db, native, None)[KEY], "4-bit");
    let official = queued(&db, "ace-music-flash-mlx-4bit", None);
    assert!(
        official.get(KEY).is_none(),
        "that engine has no such setting"
    );
}

#[test]
fn a_new_take_has_the_precision_of_its_source() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    store(&db, "source", Engine::Native);
    choose(&db, DitPrecision::Bits4);
    let take = || queued(&db, "ace-music-flash-native-4bit", Some("source"));
    assert_eq!(take()[KEY], "BF16", "older songs name none");
    db.lock()
        .execute(
            "UPDATE main.songs SET params=?1 WHERE id='source'",
            [json!({KEY: "8-bit"}).to_string()],
        )
        .unwrap();
    assert_eq!(take()[KEY], "8-bit");
}
