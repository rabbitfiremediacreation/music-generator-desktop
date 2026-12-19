//! Every way to a Flash download or song must stop at the license, whatever files already exist.
use super::{consent, runtime, Layout, PROVIDER};
use crate::{
    admission,
    catalog::{self, ProviderProfile, Selection},
    db::Database,
    hardware::Hardware,
    state::AppState,
    types::GenerateRequest,
};
use std::path::Path;
use tokio_util::sync::CancellationToken;

fn profile() -> ProviderProfile {
    catalog::catalog()
        .profiles
        .into_iter()
        .find(|profile| profile.selection.synthesis == "ace-music-flash-mlx-4bit")
        .unwrap()
}

fn mac(ram_gib: u64) -> Hardware {
    Hardware {
        ram_bytes: ram_gib << 30,
        gpu: "Apple M5 Pro".into(),
        platform: "macos",
        ..crate::hardware::inspect().clone()
    }
}

/// Files that look like a finished installation from another copy of the app.
fn place_runtime(data: &Path) {
    let layout = Layout::new(data);
    std::fs::create_dir_all(layout.environment()).unwrap();
    for file in [layout.service(), layout.environment().join("python")] {
        std::fs::write(file, b"x").unwrap();
    }
    let ready = serde_json::json!({"version": super::release::VERSION, "service_sha256": "",
        "uv_sha256": "", "python": "environment/python"});
    std::fs::write(layout.runtime().join("ready.json"), ready.to_string()).unwrap();
    assert!(runtime::installed(data));
}

fn state(root: &Path, selection: &Selection) -> AppState {
    let db = Database::open(root).unwrap();
    let mut settings = db.settings().unwrap();
    settings.setup_complete = true;
    settings.models_dir = root.join("models").to_string_lossy().into();
    selection.apply(&mut settings).unwrap();
    db.save_settings(&settings).unwrap();
    let state = AppState::new(db, root.join("resources"));
    state.restore_setup().unwrap();
    state
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[test]
fn existing_files_do_not_replace_the_license_decision() {
    let data = tempfile::tempdir().unwrap();
    let profile = profile();
    let check = || profile.ensure_runtime(data.path(), data.path(), &mac(64));
    place_runtime(data.path());
    assert_eq!(check().unwrap_err().to_string(), consent::REQUIRED);
    consent::accept_for_test(data.path());
    assert!(check().is_ok());
    consent::reset(&Layout::new(data.path())).unwrap();
    assert_eq!(check().unwrap_err().to_string(), consent::REQUIRED);
    runtime::remove(data.path()).unwrap();
    consent::accept_for_test(data.path());
    assert_eq!(check().unwrap_err().to_string(), "engine_install_required");
}

#[tokio::test]
async fn weights_are_not_requested_without_consent() {
    let root = tempfile::tempdir().unwrap();
    let selection = profile().selection;
    let state = state(root.path(), &selection);
    let mut settings = state.db.settings().unwrap();
    settings.expert_mode = true;
    let result = catalog::prepare_profile(
        &catalog::catalog(),
        &state.db,
        &settings,
        &selection,
        &CancellationToken::new(),
        |_| panic!("download started"),
    )
    .await;
    assert_eq!(result.unwrap_err().to_string(), consent::REQUIRED);
    assert!(!root.path().join("models").exists());
}

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
#[tokio::test]
async fn new_retried_and_restored_jobs_stop_at_the_license() {
    use crate::runtime::OperationKind;
    if crate::hardware::inspect().ram_bytes < 24 << 30 {
        return;
    }
    let root = tempfile::tempdir().unwrap();
    let selection = profile().selection;
    let state = state(root.path(), &selection);
    place_runtime(root.path());
    let request = GenerateRequest {
        model_selection: Some(selection.clone()),
        prompt: "Warm jazz".into(),
        duration: 30.0,
        ..Default::default()
    };
    let refused = admission::generate(&state, request.clone()).unwrap_err();
    assert_eq!(refused.to_string(), consent::REQUIRED);

    // A row accepted earlier, as it comes back after a restart with reset consent.
    let profile = catalog::generation_profile(&selection).unwrap();
    let id = state
        .db
        .enqueue_prepared(&request, Some(&profile))
        .unwrap()
        .remove(0);
    let (_, params) = state.db.claim_next().unwrap().unwrap();
    let operation = state
        .runtime
        .begin(OperationKind::Generation)
        .await
        .unwrap();
    operation.start_song(&id);
    let settings = state.db.settings().unwrap();
    let result = state
        .generate(&operation, &settings, &selection, &params, |_| {})
        .await;
    assert_eq!(result.unwrap_err().to_string(), consent::REQUIRED);
    assert!(!state.flash.service.is_running());
    drop(operation);

    state.db.fail(&id, "stopped").unwrap();
    let refused = admission::retry(&state, &id).unwrap_err();
    assert_eq!(refused.to_string(), consent::REQUIRED);
}

#[test]
fn phone_and_mcp_cannot_reach_the_engine() {
    let root = tempfile::tempdir().unwrap();
    let selection = profile().selection;
    assert_eq!(selection.provider, PROVIDER);
    let state = state(root.path(), &selection);
    consent::accept_for_test(root.path());
    let refused =
        admission::generate_for_current_profile(&state, GenerateRequest::default()).unwrap_err();
    assert_eq!(refused.to_string(), "flash_remote_unavailable");
    assert_eq!(
        admission::active_profile(&state).unwrap()["available"],
        false
    );
}
