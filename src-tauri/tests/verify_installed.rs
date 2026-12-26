//! Every test points the download address at a closed port, so a network access would fail.
use music_generator::{
    catalog::{self, Catalog, ModelTarget, Selection},
    db::Database,
    download::DownloadProgress,
    verification::ModelVerifier,
};
use sha2::{Digest, Sha256};
use std::{cell::RefCell, path::PathBuf};
use tokio_util::sync::CancellationToken;

const CONTENT: &[u8] = b"weights";

struct Library {
    root: tempfile::TempDir,
    db: Database,
    catalog: Catalog,
}

impl Library {
    /// A model folder with small copies of `files`, whose checksums the catalog expects.
    fn with(files: &[String]) -> Self {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        let mut settings = db.settings().unwrap();
        settings.models_dir = root.path().join("models").to_string_lossy().into();
        db.save_settings(&settings).unwrap();
        let mut catalog = catalog::catalog();
        catalog.base_url = "http://127.0.0.1:1".into();
        let sha256 = format!("{:x}", Sha256::digest(CONTENT));
        for asset in &mut catalog.models {
            asset.sha256.clone_from(&sha256);
        }
        let library = Self { root, db, catalog };
        for file in files {
            let path = library.path(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, CONTENT).unwrap();
        }
        library
    }

    fn path(&self, file: &str) -> PathBuf {
        self.root.path().join("models").join(file)
    }

    fn is_verified(&self, file: &str) -> bool {
        let asset = self.catalog.models.iter().find(|asset| asset.file == file);
        ModelVerifier::open(self.root.path()).is_verified(&self.path(file), &asset.unwrap().sha256)
    }

    async fn verify(
        &self,
        target: &ModelTarget,
        cancel: &CancellationToken,
        progress: impl Fn(DownloadProgress),
    ) -> Result<(), String> {
        catalog::verify_installed(&self.catalog, &self.db, target, cancel, progress)
            .await
            .map_err(|error| error.to_string())
    }

    async fn check(&self, target: &ModelTarget) -> Result<(), String> {
        self.verify(target, &CancellationToken::new(), |_| {}).await
    }
}

fn profile(provider: &str) -> (ModelTarget, Vec<String>) {
    let profile = catalog::catalog()
        .profiles
        .into_iter()
        .find(|profile| profile.selection.provider == provider && profile.files.len() > 1)
        .unwrap();
    let selection = profile.selection;
    (ModelTarget::Profile { selection }, profile.files)
}

#[tokio::test]
async fn copied_profiles_are_verified_without_activation() {
    let (target, files) = profile("heartmula");
    let library = Library::with(&files);
    let active = Selection::from_settings(&library.db.settings().unwrap());
    assert!(!files.iter().any(|file| library.is_verified(file)));

    let phases = RefCell::new(Vec::new());
    library
        .verify(&target, &CancellationToken::new(), |update| {
            phases.borrow_mut().push((update.file, update.phase));
        })
        .await
        .unwrap();

    assert!(files.iter().all(|file| library.is_verified(file)));
    let phases = phases.into_inner();
    assert!(phases.iter().all(|(_, phase)| *phase == "verifying"));
    for file in &files {
        assert!(phases.iter().any(|(reported, _)| reported == file));
    }
    let settings = library.db.settings().unwrap();
    assert_eq!(Selection::from_settings(&settings), active);
}

#[tokio::test]
async fn single_files_without_a_profile_are_verified() {
    let files = [
        "acestep-v15-xl-sft-BF16.gguf".to_owned(),
        "acestep-5Hz-lm-4B-BF16.gguf".to_owned(),
    ];
    let library = Library::with(&files);
    for (index, file) in files.iter().enumerate() {
        let target = ModelTarget::File { file: file.clone() };
        library.check(&target).await.unwrap();
        assert!(library.is_verified(file));
        assert_eq!(library.is_verified(&files[1]), index == 1);
    }
    let unknown = ModelTarget::File {
        file: "../settings.db".into(),
    };
    assert_eq!(library.check(&unknown).await.unwrap_err(), "Unknown model");
}

#[tokio::test]
async fn damaged_files_are_named_kept_and_stay_unverified() {
    let (target, files) = profile("heartmula");
    let library = Library::with(&files);
    library.check(&target).await.unwrap();
    let damaged = files.last().unwrap();
    std::fs::write(library.path(damaged), b"damaged copy").unwrap();

    assert_eq!(
        library.check(&target).await.unwrap_err(),
        format!("model_verify_damaged:{damaged}")
    );
    assert!(!library.is_verified(damaged));
    assert_eq!(
        std::fs::read(library.path(damaged)).unwrap(),
        b"damaged copy"
    );
}

#[tokio::test]
async fn missing_files_are_named_and_never_downloaded() {
    let (target, files) = profile("heartmula");
    let library = Library::with(&files[1..]);

    assert_eq!(
        library.check(&target).await.unwrap_err(),
        format!("model_verify_missing:{}", files[0])
    );
    assert!(!library.path(&files[0]).exists());
    assert!(!library.path(&format!("{}.part", files[0])).exists());
    assert!(!files[1..].iter().any(|file| library.is_verified(file)));
}

#[tokio::test]
async fn title_and_scene_models_belong_to_the_inventory_too() {
    let title = "Qwen3-0.6B-Q8_0.gguf";
    let library = Library::with(&[]);
    let target = ModelTarget::File { file: title.into() };
    let missing = format!("model_verify_missing:{title}");
    assert_eq!(library.check(&target).await.unwrap_err(), missing);

    let error = library.check(&ModelTarget::Vision).await.unwrap_err();
    assert!(error.starts_with("model_verify_missing:vision/"));
}

#[tokio::test]
async fn cancellation_keeps_finished_files_for_the_next_attempt() {
    let (target, files) = profile("heartmula");
    let library = Library::with(&files);
    let cancel = CancellationToken::new();
    let error = library
        .verify(&target, &cancel, |update| {
            // Without any bytes the file is only announced, its check has not started yet.
            if update.file == files[1] && update.downloaded > 0 {
                cancel.cancel();
            }
        })
        .await
        .unwrap_err();
    assert_eq!(error, "Operation cancelled");
    assert!(library.is_verified(&files[0]));
    assert!(!library.is_verified(&files[1]));
    library.check(&target).await.unwrap();
    assert!(files.iter().all(|file| library.is_verified(file)));
}

#[tokio::test]
async fn flash_files_still_need_the_license_decision_first() {
    let (target, files) = profile("ace-music-flash");
    let library = Library::with(&files);
    assert_eq!(
        library.check(&target).await.unwrap_err(),
        "flash_consent_required"
    );
    assert!(!files.iter().any(|file| library.is_verified(file)));
}
