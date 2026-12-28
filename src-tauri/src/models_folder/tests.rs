use super::*;
use crate::{db::Database, verification::ModelVerifier};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

struct Fixture {
    _directory: tempfile::TempDir,
    state: Arc<AppState>,
    old: PathBuf,
    target: PathBuf,
    model: PathBuf,
    stem: PathBuf,
}

fn fixture() -> Fixture {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let old = root.join("models");
    let target = root.join("elsewhere").join("models");
    std::fs::create_dir_all(root.join("data")).unwrap();
    let db = Database::open(&root.join("data")).unwrap();
    let mut settings = db.settings().unwrap();
    settings.models_dir = old.to_string_lossy().into();
    settings.songs_dir = root.join("songs").to_string_lossy().into();
    db.save_settings(&settings).unwrap();
    let model = PathBuf::from(&crate::catalog::catalog().models[0].file);
    let stem = Path::new(crate::stems::model::MODEL_FOLDER)
        .join("abc")
        .join("weights.safetensors");
    write(&old.join(&model), b"model");
    write(&old.join(&stem), b"stem");
    write(&old.join(format!("{}.part", model.display())), b"partial");
    write(&old.join("notes.txt"), b"foreign");
    Fixture {
        state: Arc::new(AppState::new(db, root.join("resources"))),
        _directory: directory,
        old,
        target,
        model,
        stem,
    }
}

fn write(path: &Path, bytes: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, bytes).unwrap();
}

fn request(fixture: &Fixture) -> Request {
    Request {
        models_dir: fixture.target.to_string_lossy().into(),
    }
}

async fn change(fixture: &Fixture) -> Result<Settings> {
    super::change(fixture.state.clone(), request(fixture), |_| Ok(()), |_| {}).await
}

fn models_dir(fixture: &Fixture) -> PathBuf {
    PathBuf::from(fixture.state.db.settings().unwrap().models_dir)
}

#[test]
fn only_app_managed_model_files_are_part_of_a_move() {
    let fixture = fixture();
    let vision = crate::vision::model::manifest().relative_paths();
    for path in &vision {
        write(&fixture.old.join(path), b"vision");
    }
    write(&fixture.old.join("vision/other.gguf"), b"foreign");
    write(&fixture.old.join("vision/incomplete.part"), b"partial");
    let files = inventory::managed_files(&fixture.old);
    let mut expected = vec![fixture.model.clone(), fixture.stem.clone()];
    expected.extend(vision);
    expected.sort();
    assert_eq!(files, expected);
}

#[tokio::test]
async fn queued_songs_keep_the_models_where_they_are() {
    let fixture = fixture();
    fixture
        .state
        .db
        .lock()
        .execute_batch(
            "INSERT INTO main.songs(id,group_id,created_at,status,caption,seed,params)
             VALUES ('queued','songs','2026-01-01','queued','Waiting',1,'{}')",
        )
        .unwrap();
    let error = change(&fixture).await.unwrap_err();
    assert_eq!(
        error.to_string(),
        "Finish or cancel queued songs before changing folders"
    );
    assert_eq!(models_dir(&fixture), fixture.old);
    assert!(fixture.old.join(&fixture.model).is_file());
}

#[tokio::test]
async fn moving_takes_managed_files_and_their_checksum_proof_along() {
    let fixture = fixture();
    let expected = format!("{:x}", Sha256::digest(b"model"));
    let mut verifier = ModelVerifier::open(&fixture.state.db.root);
    verifier
        .verify(
            &fixture.old.join(&fixture.model),
            &expected,
            &CancellationToken::new(),
            |_, _| {},
        )
        .await
        .unwrap();

    change(&fixture).await.unwrap();

    assert_eq!(models_dir(&fixture), fixture.target);
    assert_eq!(
        std::fs::read(fixture.target.join(&fixture.model)).unwrap(),
        b"model"
    );
    assert_eq!(
        std::fs::read(fixture.target.join(&fixture.stem)).unwrap(),
        b"stem"
    );
    assert!(!fixture.old.join(&fixture.model).exists());
    assert!(!fixture.old.join(&fixture.stem).exists());
    assert!(fixture.old.join("notes.txt").is_file());
    assert!(fixture
        .old
        .join(format!("{}.part", fixture.model.display()))
        .is_file());
    assert!(ModelVerifier::open(&fixture.state.db.root)
        .is_verified(&fixture.target.join(&fixture.model), &expected));
}

#[tokio::test]
async fn a_file_already_in_the_target_is_kept_and_the_original_stays() {
    let fixture = fixture();
    write(&fixture.target.join(&fixture.model), b"target copy");
    let preview = super::preview(&fixture.old, &fixture.target).unwrap();
    assert_eq!((preview.files, preview.existing), (1, 1));

    change(&fixture).await.unwrap();

    assert_eq!(
        std::fs::read(fixture.target.join(&fixture.model)).unwrap(),
        b"target copy"
    );
    assert!(fixture.old.join(&fixture.model).is_file());
    assert!(fixture.target.join(&fixture.stem).is_file());
}

#[test]
fn a_cancelled_move_puts_every_file_back() {
    let fixture = fixture();
    let plan = plan(&fixture.old, &fixture.target).unwrap();
    let cancel = CancellationToken::new();
    {
        let relocation =
            relocation::Relocation::run(&fixture.old, &fixture.target, &plan, &cancel, &|_| {})
                .unwrap();
        assert!(fixture.target.join(&fixture.model).is_file());
        drop(relocation);
    }
    assert!(fixture.old.join(&fixture.model).is_file());
    assert!(fixture.old.join(&fixture.stem).is_file());
    assert!(!fixture.target.join(&fixture.model).exists());
}

#[test]
fn the_last_phase_carries_the_complete_counts() {
    let fixture = fixture();
    let plan = plan(&fixture.old, &fixture.target).unwrap();
    let last = std::cell::RefCell::new(None);
    let _relocation = relocation::Relocation::run(
        &fixture.old,
        &fixture.target,
        &plan,
        &CancellationToken::new(),
        &|progress| {
            last.replace(Some(progress));
        },
    )
    .unwrap();
    let last = last.into_inner().unwrap();
    assert_eq!(last.phase, "committing");
    assert_eq!((last.copied_bytes, last.files), (9, 2));
}

#[test]
fn the_preview_counts_files_and_bytes_to_move() {
    let fixture = fixture();
    let preview = super::preview(&fixture.old, &fixture.target).unwrap();
    assert_eq!((preview.files, preview.bytes, preview.existing), (2, 9, 0));
    assert!(!preview.copy_required);
    assert!(preview.can_move);
}

#[tokio::test]
async fn the_current_folder_is_rejected_as_a_new_target() {
    let fixture = fixture();
    let mut same = request(&fixture);
    same.models_dir = fixture.old.to_string_lossy().into();
    let error = super::change(fixture.state.clone(), same, |_| Ok(()), |_| {})
        .await
        .unwrap_err();
    assert_eq!(error.to_string(), "models_folder_unchanged");
}

#[test]
fn a_copy_across_volumes_keeps_content_and_modification_time() {
    let fixture = fixture();
    let source = fixture.old.join(&fixture.model);
    let destination = fixture.target.join("copied.bin");
    std::fs::create_dir_all(&fixture.target).unwrap();
    let mut update = ImportProgress {
        phase: "copying",
        copied_bytes: 0,
        total_bytes: 5,
        files: 0,
        total_files: 1,
    };
    relocation::copy(
        &source,
        &destination,
        &CancellationToken::new(),
        &mut update,
        &|_| {},
    )
    .unwrap();
    assert_eq!(std::fs::read(&destination).unwrap(), b"model");
    assert_eq!(
        destination.metadata().unwrap().modified().unwrap(),
        source.metadata().unwrap().modified().unwrap()
    );
    assert_eq!(update.copied_bytes, 5);
}

#[test]
fn a_cancelled_copy_leaves_no_partial_file() {
    let fixture = fixture();
    let destination = fixture.target.join("copied.bin");
    std::fs::create_dir_all(&fixture.target).unwrap();
    let cancel = CancellationToken::new();
    cancel.cancel();
    let mut update = ImportProgress {
        phase: "copying",
        copied_bytes: 0,
        total_bytes: 5,
        files: 0,
        total_files: 1,
    };
    let result = relocation::copy(
        &fixture.old.join(&fixture.model),
        &destination,
        &cancel,
        &mut update,
        &|_| {},
    );
    assert!(matches!(result, Err(Error::Cancelled)));
    assert!(!destination.exists());
}
