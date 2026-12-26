use super::*;
use crate::{
    admission,
    db::Database,
    generation_limits::supports_extended_duration,
    state::AppState,
    types::{GenerateRequest, Song},
};
use serde_json::json;

fn selection(synthesis: &str) -> Selection {
    Selection {
        provider: "stable-audio-3".into(),
        synthesis: synthesis.into(),
        language: String::new(),
    }
}

fn sound_effects() -> Selection {
    selection("stable-audio-3-small-sfx-q8_0")
}

fn switched(labs_sound_effects: bool) -> Settings {
    Settings {
        labs_sound_effects,
        ..Default::default()
    }
}

fn range(settings: &Settings, selection: &Selection) -> (u32, u32) {
    let offered = capabilities(settings, selection).unwrap();
    (offered.min_duration, offered.max_duration)
}

/// Queue a sound without an engine. Only the limits of the model decide here.
fn queue(db: &Database, duration: f64) -> Result<Song> {
    let request = GenerateRequest {
        model_selection: Some(sound_effects()),
        prompt: "Footsteps on gravel".into(),
        instrumental: true,
        duration,
        ..Default::default()
    };
    let profile = catalog::generation_profile(&sound_effects())?;
    let ids = db.enqueue_prepared(&request, Some(&profile))?;
    db.song(&ids[0])
}

/// A constant PCM16 WAV with 1000 frames a second.
pub(crate) fn stereo(frames: u32, sample: i16) -> Vec<u8> {
    let mut wav = b"RIFF\0\0\0\0WAVEfmt \x10\0\0\0\x01\0\x02\0\xe8\x03\0\0\xa0\x0f\0\0\x04\0\x10\0data\0\0\0\0".to_vec();
    wav[4..8].copy_from_slice(&(36 + frames * 4).to_le_bytes());
    wav[40..44].copy_from_slice(&(frames * 4).to_le_bytes());
    wav.extend(sample.to_le_bytes().repeat(frames as usize * 2));
    wav
}

#[test]
fn only_the_switch_widens_the_sound_effects_model() {
    for precision in ["q8_0", "f16"] {
        let model = selection(&format!("{MODEL}-{precision}"));
        assert_eq!(range(&switched(false), &model), (5, 10));
        assert_eq!(range(&switched(true), &model), (1, 60));
    }
    let music = selection("stable-audio-3-small-music-q8_0");
    assert_eq!(range(&switched(true), &music), (5, 120));
}

#[test]
fn sound_effects_never_become_extended_songs() {
    let offered = capabilities(&switched(true), &sound_effects()).unwrap();
    assert!(!supports_extended_duration(&offered));
}

#[test]
fn new_sounds_follow_the_switch_and_keep_the_pins_of_the_catalog() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    assert!(queue(&db, 1.0).is_err());
    assert!(queue(&db, 60.0).is_err());
    assert!(queue(&db, 8.0).is_ok());

    db.save_settings(&switched(true)).unwrap();
    assert!(queue(&db, 0.99).is_err());
    assert!(queue(&db, 60.01).is_err());
    for seconds in [1.0, 60.0] {
        let song = queue(&db, seconds).unwrap();
        assert_eq!(song.params["duration"], seconds);
        assert_eq!(
            song.params["generation_profile"]["capabilities"]["max_duration"],
            10
        );
        admission::validate_saved_profile(&sound_effects(), &song.params).unwrap();
    }
}

#[test]
fn the_form_and_the_model_list_show_the_same_range() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let state = AppState::new(db, root.path().join("resources"));
    for (enabled, expected) in [(false, json!([5, 10])), (true, json!([1, 60]))] {
        let settings = switched(enabled);
        state.db.save_settings(&settings).unwrap();
        let policy =
            admission::generation_policy(&state, &settings, &sound_effects(), false).unwrap();
        let form = policy.capabilities.unwrap();
        assert_eq!(json!([form.min_duration, form.max_duration]), expected);
        let listed = crate::model_commands::catalog_data(&state).unwrap();
        let listed = listed["profiles"]
            .as_array()
            .unwrap()
            .iter()
            .find(|profile| profile["selection"] == json!(sound_effects()))
            .unwrap()["capabilities"]
            .clone();
        assert_eq!(
            json!([listed["min_duration"], listed["max_duration"]]),
            expected
        );
        assert_eq!(listed["sound_effects"] == true, enabled);
    }
}

#[test]
fn an_accepted_sound_keeps_its_length_after_the_switch_is_off() {
    let model = sound_effects();
    let pinned = catalog::capabilities(&model).unwrap();
    assert_eq!(engine_capabilities(&model, &pinned).max_duration, 60);
    let music = selection("stable-audio-3-medium-q8_0");
    let pinned = catalog::capabilities(&music).unwrap();
    assert_eq!(engine_capabilities(&music, &pinned), pinned);
}

#[test]
fn only_very_short_sounds_are_rendered_longer() {
    for (requested, rendered) in [(1.0, 2.0), (4.5, 5.5), (5.0, 5.0), (60.0, 60.0)] {
        assert_eq!(rendered_seconds(requested), rendered);
    }
}

#[test]
fn a_cut_sound_has_the_exact_length_and_ends_quietly() {
    let wav = cut(&stereo(2000, 10_000), 1.0).unwrap();
    assert_eq!(wav_facts(&wav).unwrap().frames, 1000);
    let sample = |frame: usize| {
        let at = 44 + frame * 4;
        i16::from_le_bytes([wav[at], wav[at + 1]])
    };
    assert_eq!(sample(979), 10_000);
    assert!(sample(999) < 500);
    assert!((980..999).all(|frame| sample(frame) > sample(frame + 1)));
}
