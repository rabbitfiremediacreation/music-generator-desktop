//! Every way to a Labs song or download needs the build, the switch and the license decision.
use super::{super::models, commands, selection};
use crate::{
    admission,
    catalog::{self, Catalog},
    configuration::{self, SettingsPatch},
    db::Database,
    flash::consent,
    state::AppState,
    types::{GenerateRequest, Settings},
    verification::install_for_test,
};
use std::{path::Path, sync::Arc};
use tokio_util::sync::CancellationToken;

/// An app with engine and weights in which ACE-Step is active and the Labs switch is still off.
pub(crate) fn ready_except_for_switch_and_license(data: &Path) -> AppState {
    let db = Database::open(data).unwrap();
    let settings = Settings {
        setup_complete: true,
        models_dir: data.join("models").to_string_lossy().into(),
        ..db.settings().unwrap()
    };
    db.save_settings(&settings).unwrap();
    install_for_test(data, &data.join("models"), &[selection()]);
    let resources = data.join("resources");
    let engine = super::runtime().executable(&resources);
    std::fs::create_dir_all(engine.parent().unwrap()).unwrap();
    std::fs::write(engine, b"x").unwrap();
    let state = AppState::new(db, resources);
    state.restore_setup().unwrap();
    state
}

pub(crate) fn set_switch(state: &AppState, enabled: bool) {
    let values = SettingsPatch {
        labs_flash_vulkan: Some(enabled),
        ..Default::default()
    };
    state.db.set_preferences(&values).unwrap();
}

fn request() -> GenerateRequest {
    GenerateRequest {
        model_selection: Some(selection()),
        prompt: "Warm jazz".into(),
        duration: 10.0,
        ..Default::default()
    }
}

fn generate(state: &AppState) -> Result<Vec<String>, String> {
    admission::generate(state, request()).map_err(|error| error.to_string())
}

async fn download(state: &AppState) -> Result<(), String> {
    commands::download(state, |_| panic!("download started"))
        .await
        .map_err(|error| error.to_string())
}

#[tokio::test]
async fn songs_and_downloads_need_the_switch_and_then_the_license() {
    let root = tempfile::tempdir().unwrap();
    let state = ready_except_for_switch_and_license(root.path());
    consent::accept_for_test(root.path());
    assert_eq!(generate(&state), Err("flash_vulkan_disabled".into()));
    assert_eq!(download(&state).await, Err("flash_vulkan_disabled".into()));

    consent::reset(&crate::flash::Layout::new(root.path())).unwrap();
    set_switch(&state, true);
    assert_eq!(generate(&state), Err(consent::REQUIRED.into()));
    assert_eq!(download(&state).await, Err(consent::REQUIRED.into()));

    consent::accept_for_test(root.path());
    let ids = generate(&state).unwrap();
    let song = state.db.song(&ids[0]).unwrap();
    assert_eq!(
        song.params["model_selection"]["synthesis"],
        super::SYNTHESIS
    );
    assert_eq!(
        song.params["generation_profile"]["runtime_revision"],
        super::runtime().revision
    );
}

#[test]
fn unsupported_options_never_reach_the_queue() {
    let root = tempfile::tempdir().unwrap();
    let state = ready_except_for_switch_and_license(root.path());
    set_switch(&state, true);
    consent::accept_for_test(root.path());
    let mut request = request();
    request.flash = serde_json::from_value(serde_json::json!({"compose": true})).unwrap();
    let refused = admission::generate(&state, request).unwrap_err();
    assert_eq!(refused.to_string(), "flash_vulkan_unsupported_option");
    assert_eq!(state.db.queue().unwrap()["queued"], 0);
}

/// Blank lines do not reach the engine, but the queue counts them.
#[test]
fn a_text_that_only_the_queue_refuses_gets_the_message_of_this_engine() {
    let root = tempfile::tempdir().unwrap();
    let state = ready_except_for_switch_and_license(root.path());
    set_switch(&state, true);
    consent::accept_for_test(root.path());
    let song = GenerateRequest {
        lyrics: format!("la{}", "\n".repeat(4_100)),
        instrumental: false,
        flash: serde_json::from_value(serde_json::json!({"language": "en"})).unwrap(),
        ..request()
    };
    let refused = admission::generate(&state, song).unwrap_err();
    assert_eq!(refused.to_string(), "flash_vulkan_text_too_long");
}

#[cfg(unix)]
#[tokio::test]
async fn a_waiting_song_does_not_start_after_the_switch_went_off() {
    let root = tempfile::tempdir().unwrap();
    let state = Arc::new(ready_except_for_switch_and_license(root.path()));
    set_switch(&state, true);
    consent::accept_for_test(root.path());
    let id = generate(&state).unwrap().remove(0);
    set_switch(&state, false);

    let app = tauri::test::mock_app();
    let worker = tokio::spawn(crate::jobs::worker(state.clone(), app.handle().clone()));
    let failed = loop {
        let song = state.db.song(&id).unwrap();
        if song.status == "error" {
            break song;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    };
    assert_eq!(failed.message.as_deref(), Some("flash_vulkan_disabled"));
    let refused = admission::retry(&state, &id).unwrap_err();
    assert_eq!(refused.to_string(), "flash_vulkan_disabled");
    state.begin_shutdown();
    worker.await.unwrap();
}

/// The card check and the model verification take minutes, in which the user can change their mind.
#[tokio::test]
async fn switch_and_license_count_again_right_before_download_and_start() {
    let root = tempfile::tempdir().unwrap();
    let state = ready_except_for_switch_and_license(root.path());
    set_switch(&state, true);
    consent::accept_for_test(root.path());
    let accepted = state.db.settings().unwrap();
    let cancel = CancellationToken::new();
    let params = serde_json::json!({"instrumental": true, "duration": 10});
    let labs = selection();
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
    assert_eq!(refusals().await, ["flash_vulkan_disabled"; 2]);

    set_switch(&state, true);
    consent::reset(&crate::flash::Layout::new(root.path())).unwrap();
    assert_eq!(refusals().await, [consent::REQUIRED; 2]);
}

#[test]
fn the_labs_model_never_becomes_the_active_profile() {
    let root = tempfile::tempdir().unwrap();
    let state = ready_except_for_switch_and_license(root.path());
    set_switch(&state, true);
    consent::accept_for_test(root.path());
    let hardware = crate::hardware::inspect();
    let refused = catalog::activate_cached_profile(&state.db, &selection(), hardware).unwrap_err();
    assert_eq!(refused.to_string(), "flash_vulkan_labs_only");

    let mut settings = state.db.settings().unwrap();
    selection().apply(&mut settings).unwrap();
    state.db.save_settings(&settings).unwrap();
    let phone = admission::generate_for_current_profile(&state, request()).unwrap_err();
    assert_eq!(phone.to_string(), "flash_vulkan_labs_only");
    let active = admission::active_profile(&state).unwrap();
    assert_eq!(active["available"], false);
}

#[tokio::test]
async fn the_switch_is_a_plain_preference_that_starts_switched_off() {
    let root = tempfile::tempdir().unwrap();
    let state = Arc::new(ready_except_for_switch_and_license(root.path()));
    assert!(!state.db.settings().unwrap().labs_flash_vulkan);
    for enabled in [true, false] {
        let patch: SettingsPatch =
            serde_json::from_value(serde_json::json!({"labs_flash_vulkan": enabled})).unwrap();
        let saved = configuration::save(state.clone(), patch, |_| Ok(()));
        assert_eq!(saved.await.unwrap().labs_flash_vulkan, enabled);
    }
}

#[test]
fn the_status_tells_what_is_missing_without_naming_folders() {
    let root = tempfile::tempdir().unwrap();
    let state = ready_except_for_switch_and_license(root.path());
    let status =
        || serde_json::to_value(models::status(&state, selection()).unwrap().unwrap()).unwrap();
    assert_eq!(status()["unavailable_reason"], consent::REQUIRED);
    consent::accept_for_test(root.path());
    let ready = status();
    assert!(ready["unavailable_reason"].is_null());
    assert_eq!(ready["models_ready"], true);
    assert_eq!(ready["missing_bytes"], 0);
    assert!(ready["total_bytes"].as_u64().unwrap() > 10_000_000_000);
    assert!(!ready.to_string().contains(root.path().to_str().unwrap()));

    std::fs::remove_dir_all(root.path().join("resources")).unwrap();
    assert_eq!(status()["unavailable_reason"], "engine_install_required");
}

#[test]
fn the_profile_takes_weights_and_terms_from_the_official_one() {
    let catalog = catalog::catalog();
    let labs = catalog.profile(&selection()).unwrap();
    let official = official(&catalog);
    assert_eq!(labs.files, official.files);
    assert_eq!(labs.usage.outputs, official.usage.outputs);
    assert!(!labs.capabilities.flash_service);
    assert_eq!(labs.runtime.revision.len(), 40);
    for file in catalog.required(&selection()).unwrap() {
        let source = file.source.unwrap();
        assert_eq!(source.repository, "ACE-Music/ACE-Music-V1-Flash");
    }
}

fn official(catalog: &Catalog) -> &catalog::ProviderProfile {
    let mut profiles = catalog.profiles.iter();
    profiles
        .find(|profile| profile.selection.synthesis == super::OFFICIAL)
        .unwrap()
}
