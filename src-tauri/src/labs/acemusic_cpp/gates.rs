//! Every way to a song or download of this engine needs the build, the switch and the license decision.
use super::{super::models, commands, AcemusicCppOptions, Quantization};
use crate::{
    admission,
    catalog::{self, ModelTarget, Selection},
    configuration::SettingsPatch,
    db::Database,
    flash::consent,
    inference_options::InferenceOptions,
    state::AppState,
    text_budget::song_budget,
    types::{GenerateRequest, Settings},
    verification::install_for_test,
};
use std::path::Path;
use tokio_util::sync::CancellationToken;

/// Put a file in the place of the engine. No test here starts it.
pub(crate) fn install_engine(resources: &Path) {
    let engine = super::runtime().executable(resources);
    std::fs::create_dir_all(engine.parent().unwrap()).unwrap();
    std::fs::write(engine, b"x").unwrap();
}

/// An app with engine and all weights in which ACE-Step is active and the Labs switch is still off.
fn ready_except_for_switch_and_license(data: &Path) -> AppState {
    let db = Database::open(data).unwrap();
    let settings = Settings {
        setup_complete: true,
        models_dir: data.join("models").to_string_lossy().into(),
        lm_model: crate::manifest::lm_file("0.6B"),
        ..db.settings().unwrap()
    };
    db.save_settings(&settings).unwrap();
    let selections = Quantization::ALL.map(Quantization::selection);
    install_for_test(data, &data.join("models"), &selections);
    let resources = data.join("resources");
    install_engine(&resources);
    let state = AppState::new(db, resources);
    state.restore_setup().unwrap();
    state
}

fn set_switch(state: &AppState, enabled: bool) {
    let values = SettingsPatch {
        labs_acemusic_cpp: Some(enabled),
        ..Default::default()
    };
    state.db.set_preferences(&values).unwrap();
}

fn request(selection: Selection) -> GenerateRequest {
    GenerateRequest {
        model_selection: Some(selection),
        prompt: "Warm jazz".into(),
        duration: 600.0,
        inference_options: InferenceOptions {
            acemusic_cpp: Some(AcemusicCppOptions { low_vram: true }),
            ..Default::default()
        },
        ..Default::default()
    }
}

fn generate(state: &AppState, quantization: Quantization) -> Result<Vec<String>, String> {
    admission::generate(state, request(quantization.selection())).map_err(|error| error.to_string())
}

async fn download(state: &AppState, quantization: Quantization) -> Result<(), String> {
    commands::download(state, quantization, |_| panic!("download started"))
        .await
        .map_err(|error| error.to_string())
}

#[tokio::test]
async fn songs_and_downloads_need_the_switch_and_then_the_license() {
    let root = tempfile::tempdir().unwrap();
    let state = ready_except_for_switch_and_license(root.path());
    for quantization in Quantization::ALL {
        let refusals = async || {
            [
                generate(&state, quantization).unwrap_err(),
                download(&state, quantization).await.unwrap_err(),
            ]
        };
        set_switch(&state, false);
        consent::accept_for_test(root.path());
        assert_eq!(refusals().await, ["acemusic_cpp_disabled"; 2]);

        consent::reset(&crate::flash::Layout::new(root.path())).unwrap();
        set_switch(&state, true);
        assert_eq!(refusals().await, [consent::REQUIRED; 2]);
    }
}

#[test]
fn a_waiting_song_keeps_engine_quantization_and_low_vram() {
    let root = tempfile::tempdir().unwrap();
    let state = ready_except_for_switch_and_license(root.path());
    set_switch(&state, true);
    let native = SettingsPatch {
        flash_dit_precision: Some(crate::flash::DitPrecision::Bits4),
        flash_low_vram: Some(true),
        ..Default::default()
    };
    state.db.set_preferences(&native).unwrap();
    consent::accept_for_test(root.path());
    for quantization in Quantization::ALL {
        let ids = generate(&state, quantization).unwrap();
        let params = state.db.song(&ids[0]).unwrap().params;
        assert_eq!(
            params["model_selection"]["synthesis"],
            quantization.selection().synthesis
        );
        assert_eq!(params["acemusic_cpp"]["low_vram"], true);
        // The precision chosen for the native engine does not reach this one.
        assert!(params[crate::flash::DIT_PRECISION].is_null());
        let profile = &params["generation_profile"];
        assert_eq!(profile["runtime_revision"], super::runtime().revision);
        assert_eq!(
            profile["model_revision"],
            "ecafd84bdfeb3335ef97736c56b1cd21bada8000"
        );
    }
}

/// The engine counts characters and the queue bytes. Either limit has to end in the same helpful message.
#[test]
fn the_queue_names_a_text_that_is_too_long() {
    let root = tempfile::tempdir().unwrap();
    let state = ready_except_for_switch_and_license(root.path());
    set_switch(&state, true);
    consent::accept_for_test(root.path());
    let sing = |lyrics: String| {
        let song = GenerateRequest {
            lyrics,
            instrumental: false,
            ..request(Quantization::Q8.selection())
        };
        admission::generate(&state, song).map_err(|error| error.to_string())
    };
    let too_long = || Err("acemusic_cpp_text_too_long".into());
    let description = "Warm jazz".len();
    assert!(sing("a".repeat(4_000 - description)).is_ok());
    assert_eq!(sing("a".repeat(4_001 - description)), too_long());
    let fitting = (8 * 1024 - description) / "爱".len();
    assert!(sing("爱".repeat(fitting)).is_ok());
    assert_eq!(sing("爱".repeat(fitting + 1)), too_long());
    let typed_apart = "a\u{308}".repeat(2_100);
    assert_eq!(sing(typed_apart), too_long(), "4,200 characters as typed");
}

/// Settings of a Labs song can be taken over into the normal form, which shows how much room is left.
#[test]
fn the_song_editor_shows_the_limits_of_the_labs_engines() {
    let root = tempfile::tempdir().unwrap();
    let state = ready_except_for_switch_and_license(root.path());
    let vulkan = Selection {
        synthesis: "ace-music-flash-vulkan-bf16".into(),
        ..Quantization::Q8.selection()
    };
    let mut expected = vec![(Quantization::Q8.selection(), "characters", 2_009)];
    if crate::labs::LabsEngine::FlashVulkan.offered() {
        expected.push((vulkan, "bytes", 4_009));
    }
    for (selection, unit, used) in expected {
        let song = GenerateRequest {
            lyrics: "ä".repeat(2_000),
            instrumental: false,
            ..request(selection)
        };
        let budget = song_budget(&state.db, &state.tokenizers, &song).unwrap();
        let text = serde_json::to_value(budget).unwrap()["text"].clone();
        let shown = serde_json::json!({"used": used, "limit": 4_000, "unit": unit});
        assert_eq!(text, shown);
    }
}

#[test]
fn the_other_labs_engine_refuses_the_options_of_this_one() {
    let options = InferenceOptions {
        acemusic_cpp: Some(AcemusicCppOptions::default()),
        ..Default::default()
    };
    let params = serde_json::json!({});
    let own = Quantization::Q8.selection();
    assert!(options.validate(&own, &params).is_ok());
    let other = Selection {
        synthesis: "ace-music-flash-vulkan-bf16".into(),
        ..own
    };
    assert!(options.validate(&other, &params).is_err());
}

/// Check and verification take minutes, in which the user can change their mind.
#[tokio::test]
async fn switch_and_license_count_again_right_before_download_and_start() {
    let root = tempfile::tempdir().unwrap();
    let state = ready_except_for_switch_and_license(root.path());
    set_switch(&state, true);
    consent::accept_for_test(root.path());
    let accepted = state.db.settings().unwrap();
    let cancel = CancellationToken::new();
    let params = serde_json::json!({"instrumental": true, "duration": 10});
    let labs = Quantization::Q8.selection();
    let refusals = async || {
        let start = state.generate_native(&accepted, &labs, &params, &cancel, |_| {});
        let fetch = models::fetch(&state, &labs, &cancel, |_| panic!("download started"));
        let (start, fetch) = tokio::join!(start, fetch);
        [
            start.unwrap_err().to_string(),
            fetch.unwrap_err().to_string(),
        ]
    };
    set_switch(&state, false);
    assert_eq!(refusals().await, ["acemusic_cpp_disabled"; 2]);

    set_switch(&state, true);
    consent::reset(&crate::flash::Layout::new(root.path())).unwrap();
    assert_eq!(refusals().await, [consent::REQUIRED; 2]);
}

#[test]
fn the_labs_models_never_become_the_active_profile() {
    let root = tempfile::tempdir().unwrap();
    let state = ready_except_for_switch_and_license(root.path());
    set_switch(&state, true);
    consent::accept_for_test(root.path());
    let hardware = crate::hardware::inspect();
    for quantization in Quantization::ALL {
        let selection = quantization.selection();
        let refused = catalog::activate_cached_profile(&state.db, &selection, hardware);
        assert_eq!(refused.unwrap_err().to_string(), "acemusic_cpp_labs_only");
    }
}

#[test]
fn the_status_tells_what_is_missing_without_naming_folders() {
    let root = tempfile::tempdir().unwrap();
    let state = ready_except_for_switch_and_license(root.path());
    let status = |quantization: Quantization| {
        let status = models::status(&state, quantization.selection()).unwrap();
        serde_json::to_value(status.unwrap()).unwrap()
    };
    let locked = status(Quantization::Q8);
    assert_eq!(locked["unavailable_reason"], consent::REQUIRED);
    consent::accept_for_test(root.path());
    for (quantization, bytes) in [
        (Quantization::Q8, 6_007_645_428_u64),
        (Quantization::Bf16, 10_534_361_844),
        (Quantization::Q6, 4_838_063_060),
        (Quantization::Q5, 4_389_354_452),
    ] {
        let ready = status(quantization);
        assert!(ready["unavailable_reason"].is_null());
        assert_eq!(ready["models_ready"], true);
        assert_eq!(ready["missing_bytes"], 0);
        assert_eq!(ready["max_seconds"], 600);
        assert_eq!(ready["total_bytes"], bytes);
        assert!(!ready.to_string().contains(root.path().to_str().unwrap()));
    }
    std::fs::remove_dir_all(root.path().join("resources")).unwrap();
    let missing = status(Quantization::Q8);
    assert_eq!(missing["unavailable_reason"], "engine_install_required");
}

#[test]
fn damaged_weights_count_as_missing_and_no_others_replace_them() {
    let root = tempfile::tempdir().unwrap();
    let state = ready_except_for_switch_and_license(root.path());
    set_switch(&state, true);
    consent::accept_for_test(root.path());
    let weights = Quantization::Q8.weights(&root.path().join("models"));
    std::fs::write(&weights.dit, b"damaged").unwrap();
    let status = models::status(&state, Quantization::Q8.selection()).unwrap();
    let status = serde_json::to_value(status.unwrap()).unwrap();
    assert_eq!(status["models_ready"], false);
    let refused = generate(&state, Quantization::Q8).unwrap_err();
    assert_eq!(refused, "acemusic_cpp_model_missing");
    assert_eq!(state.db.queue().unwrap()["queued"], 0);
    assert!(generate(&state, Quantization::Q6).is_ok());
}

#[test]
fn removing_a_quantization_keeps_what_the_others_need() {
    let root = tempfile::tempdir().unwrap();
    let state = ready_except_for_switch_and_license(root.path());
    let folder = root.path().join("models");
    let installed = |quantization: Quantization| {
        let files = catalog::required(&quantization.selection()).unwrap();
        files.iter().all(|model| folder.join(&model.file).is_file())
    };
    let mut left = Quantization::ALL.to_vec();
    while let Some(removed) = left.pop() {
        let selection = removed.selection();
        catalog::remove_installed(&state.db, &ModelTarget::Profile { selection }, || {}).unwrap();
        let weights = removed.weights(&folder);
        assert!(!weights.language.exists() && !weights.dit.exists());
        assert_eq!(weights.decoder.exists(), !left.is_empty());
        assert!(left.iter().copied().all(installed), "{left:?}");
    }
}

#[test]
fn the_profiles_take_abilities_and_terms_from_the_official_one() {
    let catalog = catalog::catalog();
    let mut profiles = catalog.profiles.iter();
    let official = profiles
        .find(|profile| profile.selection.synthesis == super::OFFICIAL)
        .unwrap();
    for quantization in Quantization::ALL {
        let labs = catalog.profile(&quantization.selection()).unwrap();
        assert_eq!(labs.usage.outputs, official.usage.outputs);
        assert_eq!(labs.usage.policy_url, official.usage.policy_url);
        assert!(!labs.capabilities.flash_service);
        assert_eq!(labs.runtime.revision.len(), 40);
        assert_eq!(labs.upstream_sources.len(), 1);
        assert!(catalog.required(&labs.selection).is_ok());
    }
}
