use super::*;
use crate::types::GenerateRequest;
use serde_json::{json, Value};

/// A finished song of the library with its recording.
fn song(studio: &Studio, request: GenerateRequest, facts: Value) -> String {
    let id = studio.db().enqueue(&request).unwrap().remove(0);
    let folder = PathBuf::from(studio.db().settings().unwrap().songs_dir);
    std::fs::create_dir_all(&folder).unwrap();
    write_tone(&folder.join("song.wav"), 200, 1);
    studio.db().claim_next().unwrap();
    assert!(studio.db().finish(&id, "song.wav", &facts).unwrap());
    id
}

#[tokio::test]
async fn a_library_song_brings_along_what_the_app_knows() {
    let studio = Studio::new();
    let request = GenerateRequest {
        title: "Night train".into(),
        prompt: "slow synthwave".into(),
        lyrics: "[Verse]\nThe rails are humming".into(),
        instrumental: false,
        ..Default::default()
    };
    let facts = json!({"bpm": 91.6, "keyscale": "A minor", "vocal_language": "en"});
    let id = song(&studio, request, facts);
    importing::song(&studio.state, &studio.dataset, &id)
        .await
        .unwrap();

    let recording = &studio.dataset().recordings[0];
    assert_eq!(recording.name, "Night train");
    assert_eq!(
        (&*recording.language, recording.bpm, &*recording.key),
        ("en", 92, "A minor")
    );
    assert_eq!(recording.clips[0].caption, "slow synthwave");
    assert_eq!(recording.clips[0].lyrics, "[Verse]\nThe rails are humming");
    assert_eq!(recording.usage_right, None);

    studio.db().delete_song(&id).unwrap();
    let id = &studio.dataset().recordings[0].id;
    assert!(importing::audio(&studio.db().root, id).is_ok());
}

#[tokio::test]
async fn an_instrumental_has_neither_lyrics_nor_a_language() {
    let studio = Studio::new();
    let request = GenerateRequest {
        prompt: "slow synthwave".into(),
        lyrics: "[Instrumental]".into(),
        ..Default::default()
    };
    let id = song(&studio, request, json!({"vocal_language": "en"}));
    importing::song(&studio.state, &studio.dataset, &id)
        .await
        .unwrap();
    let recording = &studio.dataset().recordings[0];
    assert_eq!(recording.name, "slow synthwave");
    assert_eq!(
        (&*recording.language, &*recording.clips[0].lyrics),
        ("", "")
    );
}

#[tokio::test]
async fn an_unfinished_song_has_no_recording_to_train_with() {
    let studio = Studio::new();
    let request = GenerateRequest {
        prompt: "slow synthwave".into(),
        ..Default::default()
    };
    let id = studio.db().enqueue(&request).unwrap().remove(0);
    let error = importing::song(&studio.state, &studio.dataset, &id).await;
    assert_eq!(error.unwrap_err().to_string(), "training_audio_missing");
}
