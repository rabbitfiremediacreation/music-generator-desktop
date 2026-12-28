use super::{
    project_management::{insert_job, insert_source},
    state,
};
use crate::{
    audio_export::AudioFormat,
    state::AppState,
    stems::{export, jobs, mix, wave},
    types::GenerateRequest,
};
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

/// Add the versions of one song to the library.
fn songs(state: &AppState, title: &str) -> Vec<String> {
    let request = GenerateRequest {
        prompt: "rain".into(),
        title: title.into(),
        variants: 2,
        ..Default::default()
    };
    let ids = state.db.enqueue(&request).unwrap();
    state
        .db
        .lock()
        .execute("UPDATE main.songs SET status='done'", [])
        .unwrap();
    ids
}

/// Store a separated project with one vocals track.
fn project(state: &AppState, song: &str) -> String {
    let source = insert_source(state, song);
    let project = insert_job(state, &source, "done", false, "2026-01-01");
    let folder = state.db.root.join("stems/projects").join(&project);
    std::fs::create_dir_all(&folder).unwrap();
    let mut audio = Vec::new();
    wave::header(&mut audio, wave::WaveFormat::Float32, 1, 44_100, 2).unwrap();
    audio.extend([0; 8]);
    std::fs::write(folder.join("vocals.wav"), audio).unwrap();
    project
}

/// Export through the queue and return the finished export.
async fn exported(state: &AppState, project: &str, kind: export::Kind) -> export::Export {
    let job = jobs::get(state, project).unwrap();
    let mut mix = mix::Mix::defaults(job.complete().unwrap());
    mix.tracks[0].name = "Gesang".into();
    let id = export::start(
        state,
        export::Request {
            project_id: project.into(),
            kind,
            mix,
            selected: vec!["vocals".into()],
            format: AudioFormat::Wav,
            wav_format: mix::WaveFormat::Float32,
            sample_rate: None,
            channels: None,
            keep_position: false,
            include_original: false,
            include_mix: true,
        },
    )
    .unwrap();
    assert!(matches!(state.db.claim_work().unwrap(), Some(jobs::Work::Export(next)) if next == id));
    export::run(state, &id, &CancellationToken::new(), || {}).await;
    let export = export::get(state, &id).unwrap();
    assert_eq!(export.status, "done", "{:?}", export.error);
    export
}

async fn filename(state: &AppState, project: &str, kind: export::Kind) -> String {
    exported(state, project, kind).await.outputs[0].file.clone()
}

fn package_files(path: &Path) -> Vec<String> {
    let mut archive = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    (0..archive.len())
        .map(|index| archive.by_index(index).unwrap().name().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn mixer_exports_carry_the_title_and_version_of_the_song() {
    let root = tempfile::tempdir().unwrap();
    let state = state(root.path(), PathBuf::new());
    let versions = songs(&state, "Regen/Lied");
    for (song, title) in versions.iter().zip(["Regen_Lied A", "Regen_Lied B"]) {
        let project = project(&state, song);
        for (kind, name) in [
            (export::Kind::Mix, "Mix.wav"),
            (export::Kind::Raw, "01-vocals-Gesang.wav"),
            (export::Kind::Processed, "01-vocals-Gesang.wav"),
        ] {
            let file = filename(&state, &project, kind).await;
            assert_eq!(file, format!("{title} - {name}"));
        }
    }
}

#[tokio::test]
async fn packages_carry_the_title_and_keep_plain_names_inside() {
    let root = tempfile::tempdir().unwrap();
    let state = state(root.path(), PathBuf::new());
    let project = project(&state, &songs(&state, "Regenlied")[1]);
    let export = exported(&state, &project, export::Kind::Package).await;
    assert_eq!(export.outputs[0].file, "Regenlied B - Stems.zip");
    let path = export::path(&state, &export.id, 0).unwrap();
    assert_eq!(
        package_files(&path),
        ["01-vocals-Gesang.wav", "mix.wav", "manifest.json"]
    );
}

#[tokio::test]
async fn mixer_exports_without_a_song_title_keep_their_names() {
    let root = tempfile::tempdir().unwrap();
    let state = state(root.path(), PathBuf::new());
    let untitled = songs(&state, "")[0].clone();
    for song in [untitled.as_str(), "deleted"] {
        let project = project(&state, song);
        for (kind, name) in [
            (export::Kind::Mix, "mix.wav"),
            (export::Kind::Raw, "01-vocals-Gesang.wav"),
            (export::Kind::Package, "stems.zip"),
        ] {
            assert_eq!(filename(&state, &project, kind).await, name);
        }
    }
}

#[tokio::test]
async fn saving_an_export_twice_never_overwrites_the_first_copy() {
    let root = tempfile::tempdir().unwrap();
    let target = tempfile::tempdir().unwrap();
    let state = state(root.path(), PathBuf::new());
    let project = project(&state, &songs(&state, "Regenlied")[0]);
    let export = exported(&state, &project, export::Kind::Mix).await;
    let saved = export::save_to(&state, &export.id, target.path()).unwrap();
    assert!(saved.join("Regenlied A - Mix.wav").is_file());
    let error = export::save_to(&state, &export.id, target.path()).unwrap_err();
    assert_eq!(error.to_string(), "stem_export_exists");
}
