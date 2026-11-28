use super::{
    project_management::{insert_job, insert_source},
    state,
};
use crate::{
    state::AppState,
    stems::{drums, layer, wave},
};
use rusqlite::params;
use serde_json::json;
use std::path::PathBuf;

const FRAMES: u64 = 44_100;

/// A completed one-track project whose "vocals" stem holds two short kick-like thumps.
fn project(state: &AppState, root: &std::path::Path) -> String {
    let source = insert_source(state, "song");
    let project = insert_job(state, &source, "done", false, "2026-01-01");
    state.db.lock().execute(
        "UPDATE stem_jobs SET result=json_set(result,'$.frames',?1,'$.source_frames',?1) WHERE id=?2",
        params![FRAMES, project],
    ).unwrap();
    let folder = root.join("stems/projects").join(&project);
    std::fs::create_dir_all(&folder).unwrap();
    let mut audio = Vec::new();
    wave::header(&mut audio, wave::WaveFormat::Float32, FRAMES, 44_100, 2).unwrap();
    for index in 0..FRAMES {
        let local = index % 22_050;
        let t = local as f64 / 44_100.0;
        let sample = if index >= 4410 && local >= 4410 {
            let t = t - 0.1;
            ((std::f64::consts::TAU * 55.0 * t).sin() * (-t * 12.0).exp() * 0.8) as f32
        } else {
            0.0
        };
        audio.extend(sample.to_le_bytes());
        audio.extend(sample.to_le_bytes());
    }
    std::fs::write(folder.join("vocals.wav"), audio).unwrap();
    project
}

fn session(hits: serde_json::Value) -> drums::Session {
    let kit = serde_json::to_value(&drums::builtin_kits()[0]).unwrap();
    serde_json::from_value(json!({
        "version": 1, "source_role": "vocals", "blend": "replace", "hits": hits, "kit": kit,
    }))
    .unwrap()
}

#[test]
fn detects_renders_and_reopens_a_drum_layer() {
    let root = tempfile::tempdir().unwrap();
    let state = state(root.path(), PathBuf::new());
    let project = project(&state, root.path());
    let cancel = state.runtime.cancellation();

    let hits = drums::detect(&state, &project, "vocals", &Default::default(), &cancel).unwrap();
    let kicks: Vec<_> = hits
        .iter()
        .map(|hit| (hit.frame, serde_json::to_value(hit.pad).unwrap()))
        .collect();
    assert_eq!(kicks.len(), 2, "{kicks:?}");
    assert!(
        kicks[0].0.abs_diff(4410) < 64 && kicks[1].0.abs_diff(26_460) < 64,
        "{kicks:?}"
    );
    assert!(kicks.iter().all(|(_, pad)| pad == "kick"));

    let session = session(serde_json::to_value(&hits).unwrap());
    let request = serde_json::from_value(json!({
        "session": session, "first": 0, "end": 22_050,
    }))
    .unwrap();
    let audition = drums::audition(&state, &project, request, &cancel).unwrap();
    assert_eq!(audition.len(), 22_050 * 16);

    let layer = drums::apply(&state, &project, session.clone(), &cancel).unwrap();
    assert_eq!(layer.name, "Drums · 808 Punch");
    let audio = std::fs::read(layer::path(&state, &project, &layer.role).unwrap()).unwrap();
    assert_eq!(audio.len() as u64, 44 + 12 + FRAMES * 8);
    assert_eq!(
        drums::session(&state, &project, &layer.role).unwrap(),
        Some(session)
    );
    assert_eq!(drums::session(&state, &project, "vocals").unwrap(), None);
}

#[test]
fn audition_rejects_long_or_inverted_ranges() {
    let root = tempfile::tempdir().unwrap();
    let state = state(root.path(), PathBuf::new());
    let project = project(&state, root.path());
    let cancel = state.runtime.cancellation();
    for (first, end) in [(100, 100), (0, FRAMES + 1)] {
        let request = serde_json::from_value(json!({
            "session": session(json!([])), "first": first, "end": end,
        }))
        .unwrap();
        assert!(drums::audition(&state, &project, request, &cancel).is_err());
    }
}

/// Screenshot fixture: real command answers for the stem in `DRUM_QA`, written to `DRUM_QA_OUT/fixture.json`.
/// `DRUM_QA=… DRUM_QA_OUT=… DRUM_QA_AT=40 cargo test --lib drum_screenshot_fixture -- --ignored`
#[test]
#[ignore]
fn drum_screenshot_fixture() {
    let input = PathBuf::from(std::env::var("DRUM_QA").unwrap());
    let out = PathBuf::from(std::env::var("DRUM_QA_OUT").unwrap());
    let at: f64 = std::env::var("DRUM_QA_AT").map_or(40.0, |value| value.parse().unwrap());
    let root = tempfile::tempdir().unwrap();
    let state = state(root.path(), PathBuf::new());
    let frames = (std::fs::metadata(&input).unwrap().len() - 56) / 8;
    let source = insert_source(&state, "song");
    let project = insert_job(&state, &source, "done", false, "2026-01-01");
    state.db.lock().execute(
        "UPDATE stem_jobs SET result=json_set(result,'$.frames',?1,'$.source_frames',?1,'$.roles',json('[\"drums\"]')) WHERE id=?2",
        params![frames, project],
    ).unwrap();
    let folder = root.path().join("stems/projects").join(&project);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::copy(&input, folder.join("drums.wav")).unwrap();
    let cancel = state.runtime.cancellation();
    let first = (at * 44_100.0) as u64 - 2 * 44_100;
    let end = first + 8 * 44_100;
    let fixture = json!({
        "frames": frames,
        "hits": drums::detect(&state, &project, "drums", &Default::default(), &cancel).unwrap(),
        "kits": drums::builtin_kits(),
        "preview": { "first": first, "end": end,
            "image": crate::stems::spectral::preview(&state, &project, "drums", first, end).unwrap() },
    });
    std::fs::write(out.join("fixture.json"), fixture.to_string()).unwrap();
}
