//! Every way to a Flash download or song must stop at the license, whatever files already exist.
use super::{consent, PROVIDER};
use crate::{
    admission,
    catalog::{self, ProviderProfile, Selection},
    db::Database,
    state::AppState,
    types::GenerateRequest,
};
use std::path::Path;
use tokio_util::sync::CancellationToken;

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
mod macos;

fn profile() -> ProviderProfile {
    catalog::catalog()
        .profiles
        .into_iter()
        .find(|profile| profile.selection.synthesis == "ace-music-flash-mlx-4bit")
        .unwrap()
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
