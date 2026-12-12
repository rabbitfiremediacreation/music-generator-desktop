use crate::{db::Database, reference_audio, types::GenerateRequest};
use serde_json::{json, Value};
use tokio_util::sync::CancellationToken;

fn stereo_wav(frames: u32, sample: u8) -> Vec<u8> {
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + frames * 4).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    wav.extend(48_000u32.to_le_bytes());
    wav.extend(192_000u32.to_le_bytes());
    wav.extend(b"\x04\0\x10\0data");
    wav.extend((frames * 4).to_le_bytes());
    wav.resize(44 + frames as usize * 4, sample);
    wav
}

fn queue_extension(db: &Database, wav: &[u8]) -> Value {
    let songs = std::path::PathBuf::from(db.settings().unwrap().songs_dir);
    std::fs::create_dir_all(&songs).unwrap();
    let source = db
        .enqueue(&GenerateRequest {
            prompt: "Funk".into(),
            duration: 60.0,
            ..Default::default()
        })
        .unwrap()
        .remove(0);
    db.claim_next().unwrap().unwrap();
    let original = songs.join("original.wav");
    std::fs::write(&original, wav).unwrap();
    assert!(db.finish(&source, "original.wav", &json!({})).unwrap());
    let request = serde_json::from_value(json!({
        "remix": {"mode": "extend", "source_song_id": source},
        "prompt": "Funk", "duration": 99, "ignore_recommended_duration": true
    }))
    .unwrap();
    let id = db.enqueue(&request).unwrap().remove(0);
    assert_ne!(source, id);
    assert_eq!(db.song(&source).unwrap().status, "done");
    assert_eq!(std::fs::read(&original).unwrap(), wav);
    let params = db.song(&id).unwrap().params;
    assert_eq!(params["remix"]["source_song_id"], source);
    params
}

#[test]
fn queues_a_separate_extension_from_measured_frames_and_keeps_a_retry_snapshot() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let wav = stereo_wav(54_000, 3);
    let params = queue_extension(&db, &wav);
    assert_eq!(params["duration"], 31.125);
    assert!(params.get("ignore_recommended_duration").is_none());
    let path =
        reference_audio::resolve(root.path(), params["reference_audio"].as_str().unwrap()).unwrap();
    assert_eq!(std::fs::read(path).unwrap(), wav);
}

#[tokio::test]
async fn repaints_after_the_last_frame_and_restores_the_original_pcm_after_normalization() {
    use axum::{
        extract::{Multipart, RawQuery},
        response::IntoResponse,
        routing::{get, post},
        Json, Router,
    };
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let mut wav = stereo_wav(54_000, 3);
    wav.splice(36..36, *b"JUNK\x02\0\0\0ab");
    let size = (wav.len() - 8) as u32;
    wav[4..8].copy_from_slice(&size.to_le_bytes());
    let params = queue_extension(&db, &wav);
    let path =
        reference_audio::resolve(root.path(), params["reference_audio"].as_str().unwrap()).unwrap();
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let router = Router::new()
        .route(
            "/synth",
            post(move |mut form: Multipart| async move {
                let part = form.next_field().await.unwrap().unwrap();
                assert_eq!(part.name(), Some("request"));
                let request: Value = serde_json::from_str(&part.text().await.unwrap()).unwrap();
                let audio = form.next_field().await.unwrap().unwrap();
                assert_eq!(audio.name(), Some("audio"));
                let source = audio.bytes().await.unwrap();
                let reference = form.next_field().await.unwrap().unwrap();
                assert_eq!(reference.name(), Some("ref_audio"));
                assert_eq!(reference.bytes().await.unwrap(), source);
                tx.send((request, source)).unwrap();
                Json(json!({"id":"test"}))
            }),
        )
        .route(
            "/job",
            get(|RawQuery(query): RawQuery| async move {
                if query.unwrap().contains("result=1") {
                    ([("content-type", "audio/wav")], stereo_wav(1_497_600, 6)).into_response()
                } else {
                    Json(json!({"status":"done"})).into_response()
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    let client = crate::engine::client::EngineClient::new(url.clone(), url, 0.01, 0.1).unwrap();
    let (output, format, meta) = client
        .remix(
            &params,
            "acestep-v15-sft-Q8_0.gguf",
            &path,
            &CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap();
    server.abort();
    let (request, audio) = rx.try_recv().unwrap();
    assert_eq!(audio, wav);
    assert_eq!(request["task_type"], "repaint");
    assert_eq!(request["repainting_start"], 1.125);
    assert_eq!(request["repainting_end"], 31.201);
    assert_eq!(request["output_format"], "wav16");
    assert_eq!(format, "wav");
    assert_eq!(crate::audio_facts::duration(&output).unwrap(), 31.125);
    assert_eq!(meta["duration"], 31.125);
    let pcm = &output[44..];
    assert_eq!(&pcm[..54_000 * 4], &wav[54..]);
    assert!(pcm[54_000 * 4..].iter().all(|&v| v == 6));
}

#[tokio::test]
async fn rejects_truncated_or_silent_continuations() {
    let source = stereo_wav(48_000, 1);
    let extension = super::Extension::read(&mut std::io::Cursor::new(&source)).unwrap();
    let file = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(file.path(), &source).unwrap();
    for (frames, sample) in [(31 * 48_000 - 1, 2), (31 * 48_000, 0)] {
        let mut render = stereo_wav(frames, sample);
        render[44..source.len()].copy_from_slice(&source[44..]);
        assert_eq!(
            extension
                .finish(file.path(), &mut render)
                .await
                .unwrap_err()
                .to_string(),
            "extend_result_invalid"
        );
    }
}

#[test]
fn fractional_seconds_do_not_round_the_engine_padding_below_thirty_seconds() {
    let source = stereo_wav(2_008_320, 1);
    let extension = super::Extension::read(&mut std::io::Cursor::new(&source)).unwrap();
    let mut request = json!({});
    extension.configure(&mut request);
    let start = request["repainting_start"].as_f64().unwrap() as f32;
    let end = request["repainting_end"].as_f64().unwrap() as f32;
    assert_eq!(start, 41.84);
    assert!(((end - start) * 48_000.0) as u32 >= 1_440_000);
}

#[test]
fn rejects_incompatible_snapshots_and_lossy_output_before_queueing() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let folder = root.path().join("reference-audio");
    std::fs::create_dir_all(&folder).unwrap();
    let id = "a".repeat(64);
    let path = folder.join(format!("{id}.wav"));
    let mut request: GenerateRequest = serde_json::from_value(json!({
        "remix": {"mode":"extend"}, "reference_audio":id, "prompt":"Funk"
    }))
    .unwrap();
    let mut wav = stereo_wav(48_000, 4);
    wav[24..28].copy_from_slice(&44_100u32.to_le_bytes());
    wav[28..32].copy_from_slice(&176_400u32.to_le_bytes());
    std::fs::write(&path, wav).unwrap();
    assert_eq!(
        db.enqueue(&request).unwrap_err().to_string(),
        "extend_source_format"
    );
    std::fs::write(&path, stereo_wav(48_000, 4)).unwrap();
    request.inference_options.ace = Some(super::AceOptions {
        output_format: Some("mp3".into()),
        ..Default::default()
    });
    assert!(db.enqueue(&request).is_err());
    assert!(!db.busy().unwrap());
}
