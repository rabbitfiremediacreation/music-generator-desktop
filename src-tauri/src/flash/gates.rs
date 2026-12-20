//! Every way to a Flash download or song must stop at the license, whatever files already exist.
use super::consent;
use crate::{
    catalog::{self, ProviderProfile, Selection},
    db::Database,
    state::AppState,
};
use std::path::Path;
use tokio_util::sync::CancellationToken;

#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
pub(crate) mod macos;

pub(crate) fn profile() -> ProviderProfile {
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
