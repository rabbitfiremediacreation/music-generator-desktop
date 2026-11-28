use super::*;
use crate::{db::Database, runtime::OperationKind, types::GenerateRequest};
use std::path::PathBuf;

/// A configured installation whose current model folder already holds one model file.
struct Installation {
    root: tempfile::TempDir,
    state: Arc<AppState>,
    installed_model: PathBuf,
}

impl Installation {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        let mut settings = db.settings().unwrap();
        settings.setup_complete = true;
        db.save_settings(&settings).unwrap();
        let installed_model = PathBuf::from(&settings.models_dir).join("installed.gguf");
        std::fs::create_dir_all(installed_model.parent().unwrap()).unwrap();
        std::fs::write(&installed_model, b"model bytes").unwrap();
        let state = Arc::new(AppState::new(db, root.path().join("resources")));
        state.restore_setup().unwrap();
        Self {
            root,
            state,
            installed_model,
        }
    }

    fn target(&self) -> String {
        self.root
            .path()
            .join("external")
            .join("models")
            .to_string_lossy()
            .into()
    }

    fn models_dir(&self) -> String {
        self.state.db.settings().unwrap().models_dir
    }

    async fn change_to(&self, models_dir: String) -> Result<Settings> {
        save(
            self.state.clone(),
            SettingsPatch {
                models_dir: Some(models_dir),
                ..Default::default()
            },
            |_| Ok(()),
        )
        .await
    }
}

#[tokio::test]
async fn changing_the_model_folder_only_switches_the_path() {
    let installation = Installation::new();
    let before = installation.state.db.settings().unwrap();
    let target = installation.target();

    let saved = installation.change_to(target.clone()).await.unwrap();

    assert_eq!(saved.models_dir, target);
    assert_eq!(installation.models_dir(), target);
    assert!(Path::new(&target).is_dir());
    assert_eq!(std::fs::read_dir(&target).unwrap().count(), 0);
    assert_eq!(
        std::fs::read(&installation.installed_model).unwrap(),
        b"model bytes"
    );
    assert_eq!(saved.songs_dir, before.songs_dir);
    assert_eq!(saved.lm_model, before.lm_model);
    assert!(saved.setup_complete);
    assert!(installation.state.runtime.is_ready());
    assert!(!installation.state.runtime.is_busy());
}

#[tokio::test]
async fn an_empty_model_folder_restores_the_default_location() {
    let installation = Installation::new();
    installation.change_to(installation.target()).await.unwrap();

    let saved = installation.change_to(String::new()).await.unwrap();

    assert_eq!(
        Path::new(&saved.models_dir),
        installation.root.path().join("models")
    );
}

#[tokio::test]
async fn a_relative_model_folder_is_rejected_without_side_effects() {
    let installation = Installation::new();
    let before = installation.models_dir();

    assert!(installation.change_to("relative".into()).await.is_err());

    assert_eq!(installation.models_dir(), before);
    assert!(!installation.state.runtime.is_busy());
}

#[tokio::test]
async fn the_model_folder_cannot_change_while_a_download_runs() {
    let installation = Installation::new();
    let before = installation.models_dir();
    let transfer = installation
        .state
        .runtime
        .transfer("stems", "htdemucs")
        .unwrap();

    assert!(installation.change_to(installation.target()).await.is_err());
    assert_eq!(installation.models_dir(), before);
    assert!(!Path::new(&installation.target()).exists());

    drop(transfer);
    installation.change_to(installation.target()).await.unwrap();
}

#[tokio::test]
async fn downloads_cannot_start_while_the_model_folder_changes() {
    let installation = Installation::new();
    let change = Change::begin(installation.state.clone(), OperationKind::ModelFolder).unwrap();

    assert!(installation
        .state
        .runtime
        .transfer("models", "title")
        .is_err());

    drop(change);
    assert!(installation
        .state
        .runtime
        .transfer("models", "title")
        .is_ok());
}

#[tokio::test]
async fn the_model_folder_cannot_change_while_songs_are_queued() {
    let installation = Installation::new();
    let before = installation.models_dir();
    installation
        .state
        .db
        .enqueue(&GenerateRequest {
            prompt: "waiting song".into(),
            variants: 1,
            ..Default::default()
        })
        .unwrap();

    assert!(installation.change_to(installation.target()).await.is_err());
    assert_eq!(installation.models_dir(), before);
}

#[tokio::test]
async fn saving_the_unchanged_model_folder_keeps_queued_songs_admissible() {
    let installation = Installation::new();
    installation
        .state
        .db
        .enqueue(&GenerateRequest {
            prompt: "waiting song".into(),
            variants: 1,
            ..Default::default()
        })
        .unwrap();

    let saved = installation
        .change_to(installation.models_dir())
        .await
        .unwrap();

    assert_eq!(saved.models_dir, installation.models_dir());
}

#[tokio::test]
async fn a_legacy_xl_selection_does_not_block_switching_to_an_empty_folder() {
    let installation = Installation::new();
    let mut settings = installation.state.db.settings().unwrap();
    settings.dit = "xl".into();
    settings.synthesis_model.clear();
    installation.state.db.save_settings(&settings).unwrap();

    let saved = installation.change_to(installation.target()).await.unwrap();

    assert_eq!(saved.models_dir, installation.target());
    assert_eq!(saved.dit, "xl");
}
