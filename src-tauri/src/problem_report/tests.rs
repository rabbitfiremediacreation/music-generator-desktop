use super::*;
use crate::types::GenerateRequest;

fn state(root: &Path) -> AppState {
    AppState::new(Database::open(root).unwrap(), root.join("resources"))
}

#[test]
fn a_report_names_settings_and_errors_but_neither_paths_nor_song_texts() {
    let root = tempfile::tempdir().unwrap();
    let state = state(root.path());
    let request = GenerateRequest {
        prompt: "private prompt".into(),
        title: "private title".into(),
        lyrics: "private lyrics".into(),
        ..Default::default()
    };
    state.db.enqueue(&request).unwrap();
    let (id, _) = state.db.claim_next().unwrap().unwrap();
    let path = root.path().display().to_string();
    let error = format!("Engine crashed: {path}/models/a.gguf ```@someone");
    state.db.fail(&id, &error).unwrap();

    let report = markdown(&state);
    for expected in [
        env!("CARGO_PKG_VERSION"),
        std::env::consts::ARCH,
        "\"export_format\": \"wav\"",
        "\"models_folder\": \"default\"",
        "\"debug_tools\": false",
        "Engine crashed: [models]/a.gguf '''@someone",
    ] {
        assert!(report.contains(expected), "{expected}: {report}");
    }
    for hidden in ["private", path.as_str()] {
        assert!(!report.contains(hidden), "{hidden}: {report}");
    }
    assert_eq!(report.matches("```").count(), 6);
}

#[test]
fn only_the_latest_errors_are_listed() {
    let root = tempfile::tempdir().unwrap();
    let state = state(root.path());
    assert_eq!(failures(&state.db).unwrap(), "none");
    for number in 0..7 {
        let request = GenerateRequest {
            prompt: "piano".into(),
            ..Default::default()
        };
        state.db.enqueue(&request).unwrap();
        let (id, _) = state.db.claim_next().unwrap().unwrap();
        let error = format!("error {number} {}", "x".repeat(700));
        state.db.fail(&id, &error).unwrap();
    }
    let failures = failures(&state.db).unwrap();
    assert_eq!(failures.lines().count(), 5);
    assert!(failures.lines().next().unwrap().contains("error 6 "));
    assert!(failures.lines().all(|line| line.ends_with('…')));
}

#[test]
fn unreadable_settings_do_not_prevent_the_report() {
    let root = tempfile::tempdir().unwrap();
    let state = state(root.path());
    state.db.lock().execute("DROP TABLE settings", []).unwrap();
    state
        .db
        .lock()
        .execute("DROP TABLE main.songs", [])
        .unwrap();
    let report = markdown(&state);
    assert!(report.contains(env!("CARGO_PKG_VERSION")));
    assert_eq!(report.matches("could not be read").count(), 2, "{report}");
}
