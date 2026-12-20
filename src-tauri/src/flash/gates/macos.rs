//! Gates that need a profile this Mac could run, so a missing license is the only obstacle.
use super::{profile, state};
use crate::{
    admission, catalog,
    flash::{consent, release, runtime, Layout},
    hardware::Hardware,
    runtime::OperationKind,
    state::AppState,
    types::GenerateRequest,
    verification::install_for_test,
};
use std::path::Path;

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
    let ready = serde_json::json!({"version": release::VERSION, "service_sha256": "",
        "uv_sha256": "", "python": "environment/python"});
    std::fs::write(layout.runtime().join("ready.json"), ready.to_string()).unwrap();
    assert!(runtime::installed(data));
}

/// An app in which only the license decision is missing, or nothing on a Mac with little memory.
pub(crate) fn ready_except_for_license(data: &Path) -> Option<AppState> {
    if crate::hardware::inspect().ram_bytes < 24 << 30 {
        return None;
    }
    let selection = profile().selection;
    let state = state(data, &selection);
    place_runtime(data);
    install_for_test(data, &data.join("models"), &[selection]);
    Some(state)
}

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
async fn new_retried_and_restored_jobs_stop_at_the_license() {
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
