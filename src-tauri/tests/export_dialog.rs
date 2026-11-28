use music_generator::{
    db::Database,
    exports::{export_with_dialog, ExportRequest, SaveDialog},
    types::GenerateRequest,
};
use serde_json::json;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio_util::sync::CancellationToken;

fn library(root: &Path) -> (Arc<Database>, String) {
    let db = Arc::new(Database::open(root).unwrap());
    let id = db
        .enqueue(&GenerateRequest {
            prompt: "rain".into(),
            variants: 1,
            ..Default::default()
        })
        .unwrap()[0]
        .clone();
    db.claim_next().unwrap();
    let dir = PathBuf::from(db.settings().unwrap().songs_dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("original.wav"), b"lossless original").unwrap();
    db.finish(&id, "original.wav", &json!({"lyrics": "falling softly"}))
        .unwrap();
    (db, id)
}

fn request(value: serde_json::Value) -> ExportRequest {
    serde_json::from_value(value).unwrap()
}

#[tokio::test]
async fn export_writes_only_to_the_destination_chosen_in_the_native_dialog() {
    let root = tempfile::tempdir().unwrap();
    let downloads = tempfile::tempdir().unwrap();
    let chosen = tempfile::tempdir().unwrap();
    let (db, id) = library(root.path());
    let destination = chosen.path().join("Picked.txt");
    let expected = SaveDialog {
        title: "Export lyrics".into(),
        default_path: downloads.path().join("Rain.txt"),
        extension: Some("txt".into()),
    };
    let picked = destination.clone();
    let exported = export_with_dialog(
        db.clone(),
        root.path().into(),
        request(
            json!({"kind": "lyrics", "id": id, "filename": "Rain.txt", "title": "Export lyrics"}),
        ),
        downloads.path(),
        CancellationToken::new(),
        move |dialog| {
            assert_eq!(dialog, expected);
            Some(picked)
        },
    )
    .await
    .unwrap();
    assert!(exported);
    assert_eq!(
        std::fs::read_to_string(&destination).unwrap(),
        "falling softly"
    );
    assert_eq!(
        db.export_default_path("Next.wav", downloads.path())
            .unwrap(),
        chosen.path().join("Next.wav")
    );
}

#[test]
fn export_requests_cannot_carry_a_destination() {
    let error = serde_json::from_value::<ExportRequest>(json!({
        "kind": "lyrics", "id": "one", "filename": "Rain.txt", "title": "Export",
        "destination": "/outside/Rain.txt",
    }))
    .expect_err("a webview-supplied destination must be rejected");
    assert!(error.to_string().contains("destination"));
}

#[tokio::test]
async fn cancelled_dialog_exports_nothing_and_keeps_the_remembered_directory() {
    let root = tempfile::tempdir().unwrap();
    let downloads = tempfile::tempdir().unwrap();
    let (db, id) = library(root.path());
    let exported = export_with_dialog(
        db.clone(),
        root.path().into(),
        request(
            json!({"kind": "audio", "id": id, "filename": "Rain.wav", "title": "Export audio"}),
        ),
        downloads.path(),
        CancellationToken::new(),
        |_| None,
    )
    .await
    .unwrap();
    assert!(!exported);
    assert_eq!(std::fs::read_dir(downloads.path()).unwrap().count(), 0);
    assert_eq!(
        db.export_default_path("Rain.wav", downloads.path())
            .unwrap(),
        downloads.path().join("Rain.wav")
    );
}

#[tokio::test]
async fn unknown_export_kinds_fail_before_a_dialog_opens() {
    let root = tempfile::tempdir().unwrap();
    let (db, id) = library(root.path());
    let result = export_with_dialog(
        db,
        root.path().into(),
        request(json!({"kind": "database", "id": id, "filename": "music.db", "title": "Export"})),
        root.path(),
        CancellationToken::new(),
        |_| panic!("an invalid request must not open a dialog"),
    )
    .await;
    assert_eq!(result.unwrap_err().to_string(), "Unknown export format");
}

#[tokio::test]
async fn dialog_suggestions_stay_inside_the_export_directory() {
    let root = tempfile::tempdir().unwrap();
    let downloads = tempfile::tempdir().unwrap();
    let (db, id) = library(root.path());
    let expected = downloads.path().join(".._.._Rain.zip");
    export_with_dialog(
        db,
        root.path().into(),
        request(json!({"kind": "zip", "folder": "", "id": id, "filename": "../../Rain.zip", "title": "Export"})),
        downloads.path(),
        CancellationToken::new(),
        move |dialog| {
            assert_eq!(dialog.default_path, expected);
            assert_eq!(dialog.extension.as_deref(), Some("zip"));
            None
        },
    )
    .await
    .unwrap();
}
