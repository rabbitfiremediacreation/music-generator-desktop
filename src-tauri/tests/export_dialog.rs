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
        default_path: downloads.path().join("rain.txt"),
        extension: Some("txt".into()),
    };
    let picked = destination.clone();
    let exported = export_with_dialog(
        db.clone(),
        root.path().into(),
        request(json!({"kind": "lyrics", "id": id, "extension": "txt", "title": "Export lyrics"})),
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

#[tokio::test]
async fn a_corrected_chord_sheet_becomes_a_pdf_with_all_its_pages() {
    let root = tempfile::tempdir().unwrap();
    let chosen = tempfile::tempdir().unwrap();
    let (db, id) = library(root.path());
    let destination = chosen.path().join("Sheet.pdf");
    std::fs::write(&destination, "older file").unwrap();
    let picked = destination.clone();
    let run = |column: u16, text: &str| json!({ "column": column, "text": text });
    let sheet = json!({
        "title": "rain",
        "notice": [run(0, "Chords from the AI score")],
        "pages": [
            { "lines": [[run(0, "Am    G")], [run(0, "Grüße vom Meer")], [], [run(0, "海"), run(2, " blue")]] },
            { "lines": [[run(0, "Second page")]] },
        ],
    });
    export_with_dialog(
        db,
        root.path().into(),
        request(json!({
            "kind": "chord_sheet", "id": id, "extension": "pdf", "title": "Save", "sheet": sheet,
        })),
        chosen.path(),
        CancellationToken::new(),
        move |dialog| {
            assert!(dialog.default_path.ends_with("rain - Chords.pdf"));
            Some(picked)
        },
    )
    .await
    .unwrap();
    let pdf = std::fs::read(&destination).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    let pdf = String::from_utf8_lossy(&pdf);
    assert!(pdf.contains("/Count 2"), "the PDF has two pages");
}

#[tokio::test]
async fn a_lead_sheet_is_drawn_from_the_shapes_of_its_staves() {
    let root = tempfile::tempdir().unwrap();
    let chosen = tempfile::tempdir().unwrap();
    let (db, id) = library(root.path());
    let destination = chosen.path().join("Notes.pdf");
    let export = |path: &str| {
        let staff = json!({
            "width": 680, "height": 100,
            "shapes": [{ "path": path, "matrix": [1, 0, 0, 1, 0, -20] }],
            "texts": [{
                "line": [{ "column": 0, "text": "Am7" }],
                "x": 40, "y": 12, "size": 15, "centred": true,
            }],
        });
        let sheet = json!({
            "title": "rain", "notice": [], "pages": [{ "lines": [], "staves": [staff] }],
        });
        let picked = destination.clone();
        export_with_dialog(
            db.clone(),
            root.path().into(),
            request(json!({
                "kind": "lead_sheet", "id": id, "extension": "pdf", "title": "Save", "sheet": sheet,
            })),
            chosen.path(),
            CancellationToken::new(),
            move |dialog| {
                assert!(dialog.default_path.ends_with("rain - Lead sheet.pdf"));
                Some(picked)
            },
        )
    };
    export("M 0 30 l 680 0 0 1 c -9 1 -20 1 -680 0 z")
        .await
        .unwrap();
    assert!(std::fs::read(&destination).unwrap().starts_with(b"%PDF-"));
    export("not a path").await.unwrap_err();
}

#[test]
fn export_requests_cannot_carry_a_destination() {
    let error = serde_json::from_value::<ExportRequest>(json!({
        "kind": "lyrics", "id": "one", "extension": "txt", "title": "Export",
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
        request(json!({"kind": "audio", "id": id, "extension": "wav", "title": "Export audio"})),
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
        request(json!({"kind": "database", "id": id, "extension": "db", "title": "Export"})),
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
    let expected = downloads.path().join("Music Generator._.._zip");
    export_with_dialog(
        db,
        root.path().into(),
        request(json!({"kind": "zip", "folder": "", "id": id, "extension": "/../zip", "title": "Export"})),
        downloads.path(),
        CancellationToken::new(),
        move |dialog| {
            assert_eq!(dialog.default_path, expected);
            None
        },
    )
    .await
    .unwrap();
}

/// The filename the dialog suggests for a request, without exporting anything.
async fn suggestion(db: &Arc<Database>, value: serde_json::Value) -> String {
    let (sender, receiver) = std::sync::mpsc::channel();
    export_with_dialog(
        db.clone(),
        db.root.clone(),
        request(value),
        &db.root,
        CancellationToken::new(),
        move |dialog| {
            sender.send(dialog.default_path).unwrap();
            None
        },
    )
    .await
    .unwrap();
    let path = receiver.recv().unwrap();
    path.file_name().unwrap().to_str().unwrap().into()
}

#[tokio::test]
async fn versions_of_a_song_get_different_names_for_every_kind_of_export() {
    let root = tempfile::tempdir().unwrap();
    let db = Arc::new(Database::open(root.path()).unwrap());
    let versions = db
        .enqueue(&GenerateRequest {
            prompt: "rain".into(),
            title: "Don't Go: ".to_string() + &"Regen".repeat(40),
            variants: 2,
            ..Default::default()
        })
        .unwrap();
    let title = format!("Don't Go_ {}", "Regen".repeat(14));
    for (id, letter) in versions.iter().zip(["A", "B"]) {
        for (kind, extension) in [
            ("audio", "wav"),
            ("lyrics", "txt"),
            ("midi", "mid"),
            ("score_midi", "mid"),
        ] {
            let request =
                json!({"kind": kind, "id": id, "extension": extension, "title": "Export"});
            assert_eq!(
                suggestion(&db, request).await,
                format!("{title} {letter}.{extension}")
            );
        }
    }
}

#[tokio::test]
async fn archives_are_named_after_their_folder() {
    let root = tempfile::tempdir().unwrap();
    let db = Arc::new(Database::open(root.path()).unwrap());
    let folder = db.folder_save(None, "Demos: Herbst?").unwrap()["id"].clone();
    for (folder, expected) in [
        (folder, "Demos_ Herbst.zip"),
        (json!(""), "Music Generator.zip"),
        (json!("none"), "Music Generator.zip"),
        (json!(null), "Music Generator.zip"),
    ] {
        let request =
            json!({"kind": "zip", "folder": folder, "extension": "zip", "title": "Export"});
        assert_eq!(suggestion(&db, request).await, expected);
    }
}
