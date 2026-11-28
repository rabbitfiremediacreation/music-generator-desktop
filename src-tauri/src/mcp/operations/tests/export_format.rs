//! Agents choose the audio format per export without changing the studio preference.
use super::*;
use crate::audio_export::AudioFormat;

/// A 0.1 second mono 16-bit PCM WAV that real encoders accept.
fn silent_wav() -> Vec<u8> {
    let samples = 4_410_u32;
    let data = samples * 2;
    let mut bytes = Vec::with_capacity(44 + data as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&44_100_u32.to_le_bytes());
    bytes.extend_from_slice(&88_200_u32.to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data.to_le_bytes());
    bytes.resize(44 + data as usize, 0);
    bytes
}

/// Store a finished song whose audio is a WAV file in the library directory.
fn finished_song(state: &AppState) -> String {
    finished_song_file(state, "finished.wav", &silent_wav())
}

/// Store a finished song whose library audio file is `name` with `bytes`.
fn finished_song_file(state: &AppState, name: &str, bytes: &[u8]) -> String {
    let id = state
        .db
        .enqueue(&GenerateRequest {
            prompt: "Export me".into(),
            ..Default::default()
        })
        .unwrap()
        .remove(0);
    state.db.claim_next().unwrap();
    let directory = std::path::PathBuf::from(state.db.settings().unwrap().songs_dir);
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(directory.join(name), bytes).unwrap();
    assert!(state.db.finish(&id, name, &json!({})).unwrap());
    id
}

/// Persist a studio export preference so tests can prove a per-call format leaves it unchanged.
fn prefer(state: &AppState, format: &str) {
    let settings = crate::types::Settings {
        export_format: format.into(),
        ..state.db.settings().unwrap()
    };
    state.db.save_settings(&settings).unwrap();
}

async fn export(
    state: &Arc<AppState>,
    app: &tauri::App<tauri::test::MockRuntime>,
    args: Value,
) -> Result<Value> {
    call("export_file", args, state.clone(), app.handle())
        .await
        .unwrap()
}

#[tokio::test]
async fn explicit_format_overrides_the_studio_preference_for_one_export() {
    let (root, state, app) = fixture();
    let id = finished_song(&state);
    prefer(&state, "mp3_320");
    let destination = root.path().join("copy.wav");
    let accepted = export(
        &state,
        &app,
        json!({"kind":"audio","id":id,"destination":destination,"format":"wav"}),
    )
    .await
    .unwrap();
    let finished = terminal(app.handle(), accepted["operation_id"].as_str().unwrap()).await;
    assert_eq!(finished["status"], "completed", "{finished}");
    assert_eq!(std::fs::read(&destination).unwrap(), silent_wav());
    assert_eq!(state.db.settings().unwrap().export_format, "mp3_320");
}

#[tokio::test]
async fn explicit_format_requires_its_extension_and_an_audio_export() {
    let (root, state, app) = fixture();
    let id = finished_song(&state);
    for args in [
        json!({"kind":"audio","id":id,"destination":root.path().join("song.mp3"),"format":"wav"}),
        json!({"kind":"lyrics","id":id,"destination":root.path().join("song.txt"),"format":"mp3"}),
    ] {
        assert!(export(&state, &app, args.clone()).await.is_err(), "{args}");
    }
    assert!(!state.runtime.is_busy());
}

#[tokio::test]
async fn formats_without_a_local_encoder_are_rejected_before_starting() {
    let (root, state, app) = fixture();
    let id = finished_song(&state);
    let available = crate::audio_export::available(&state.resources);
    let Some(missing) = AudioFormat::ALL
        .into_iter()
        .find(|format| !available.contains(format))
    else {
        return; // Every encoder is installed on this machine.
    };
    let extension = missing.extension().unwrap();
    let error = export(
        &state,
        &app,
        json!({"kind":"audio","id":id,"destination":root.path().join(format!("song.{extension}")),
            "format":missing}),
    )
    .await
    .unwrap_err();
    assert!(error.to_string().contains("export_formats"), "{error}");
}

#[tokio::test]
async fn mp3_export_encodes_when_an_encoder_is_available() {
    let (root, state, app) = fixture();
    // Encoders run under the engine supervisor, which only QA builds provide to unit tests.
    if std::env::var_os("MUSIC_STEM_QA_SUPERVISOR").is_none()
        || !crate::audio_export::available(&state.resources).contains(&AudioFormat::Mp3_320)
    {
        return;
    }
    let id = finished_song(&state);
    let destination = root.path().join("song.mp3");
    let accepted = export(
        &state,
        &app,
        json!({"kind":"audio","id":id,"destination":destination,"format":"mp3_320"}),
    )
    .await
    .unwrap();
    let finished = terminal(app.handle(), accepted["operation_id"].as_str().unwrap()).await;
    assert_eq!(finished["status"], "completed", "{finished}");
    let encoded = std::fs::read(&destination).unwrap();
    assert!(
        encoded.starts_with(b"ID3") || encoded.first() == Some(&0xff),
        "not an MP3 stream"
    );
}

#[tokio::test]
async fn context_settings_list_the_locally_available_export_formats() {
    let (_root, state, _app) = fixture();
    let settings = settings(&state).unwrap();
    let listed: Vec<AudioFormat> =
        serde_json::from_value(settings["export_formats"].clone()).unwrap();
    assert_eq!(listed, crate::audio_export::available(&state.resources));
}

#[tokio::test]
async fn saved_wav_preference_keeps_the_source_file_and_its_extension() {
    let (root, state, app) = fixture();
    // The studio has always treated the saved "wav" preference as "keep the original file".
    let id = finished_song_file(&state, "imported.mp3", b"ID3 legacy mp3 bytes");
    prefer(&state, "wav");
    let mislabeled = root.path().join("song.wav");
    let rejected = export(
        &state,
        &app,
        json!({"kind":"audio","id":id,"destination":mislabeled}),
    )
    .await;
    assert!(
        rejected.is_err(),
        "MP3 bytes must not be written to a .wav file"
    );
    assert!(!mislabeled.exists());
    let destination = root.path().join("song.mp3");
    let accepted = export(
        &state,
        &app,
        json!({"kind":"audio","id":id,"destination":destination}),
    )
    .await
    .unwrap();
    let finished = terminal(app.handle(), accepted["operation_id"].as_str().unwrap()).await;
    assert_eq!(finished["status"], "completed", "{finished}");
    assert_eq!(
        std::fs::read(&destination).unwrap(),
        b"ID3 legacy mp3 bytes"
    );
}
