use super::*;
use crate::{db::Database, synthesis_policy::Backend, types::CpuIterationBehavior};
use reqwest::header::{AUTHORIZATION, CONTENT_DISPOSITION, CONTENT_RANGE, RANGE};
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::io::AsyncWriteExt;
use tokio::time::{timeout, Duration};

fn wav(samples: usize) -> Vec<u8> {
    let data = (samples * 2) as u32;
    let mut out = Vec::new();
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&8000u32.to_le_bytes());
    out.extend_from_slice(&16000u32.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    out.extend((0..samples * 2).map(|i| (i % 251) as u8));
    out
}

struct Fixture {
    _root: tempfile::TempDir,
    state: Arc<AppState>,
    changes: Arc<AtomicUsize>,
    song: String,
    audio: Vec<u8>,
    base: String,
    onboarding: String,
    web_port: u16,
    http: reqwest::Client,
}

impl Fixture {
    async fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        let folder = db.folder_save(None, "Demos").unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string();
        let ids = db
            .enqueue(&GenerateRequest {
                prompt: "warm piano".into(),
                title: "Rain Song".into(),
                variants: 2,
                folder_id: Some(folder),
                ..Default::default()
            })
            .unwrap();
        db.claim_next().unwrap();
        let songs = std::path::PathBuf::from(db.settings().unwrap().songs_dir);
        std::fs::create_dir_all(&songs).unwrap();
        let audio = wav(4000);
        std::fs::write(songs.join(format!("{}.wav", ids[0])), &audio).unwrap();
        db.finish(
            &ids[0],
            &format!("{}.wav", ids[0]),
            &json!({"bpm":120,"keyscale":"C major","vocal_language":"en","duration":"0.5"}),
        )
        .unwrap();
        // The second variant is rendering now.
        db.claim_next().unwrap();
        let state = Arc::new(AppState::new(db, root.path().join("resources")));
        let changes = Arc::new(AtomicUsize::new(0));
        let counter = changes.clone();
        let changed: Changed = Arc::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
        });
        let status = set(&state, changed, Some(true), false, 0).await.unwrap();
        Self {
            _root: root,
            base: format!("https://127.0.0.1:{}", status.web_port),
            onboarding: format!("http://127.0.0.1:{}", status.port),
            web_port: status.web_port,
            http: tls_tests::trusted_client(&state),
            state,
            changes,
            song: ids[0].clone(),
            audio,
        }
    }

    async fn tls_connection(&self) -> tokio_rustls::client::TlsStream<tokio::net::TcpStream> {
        use tokio_rustls::rustls;
        let mut roots = rustls::RootCertStore::empty();
        roots.add(certificate(&self.state).unwrap().into()).unwrap();
        let config = rustls::ClientConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
        let tcp = tokio::net::TcpStream::connect(("127.0.0.1", self.web_port))
            .await
            .unwrap();
        tokio_rustls::TlsConnector::from(Arc::new(config))
            .connect("localhost".try_into().unwrap(), tcp)
            .await
            .unwrap()
    }

    fn token(&self) -> String {
        token(&self.state).unwrap()
    }

    fn get(&self, path: &str) -> reqwest::RequestBuilder {
        self.http
            .get(format!("{}{path}", self.base))
            .header(AUTHORIZATION, format!("Bearer {}", self.token()))
    }

    fn send(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        self.http
            .request(method, format!("{}{path}", self.base))
            .header(AUTHORIZATION, format!("Bearer {}", self.token()))
    }
}

#[tokio::test]
async fn pwa_library_revalidates_cards_and_folders_independently_of_queue_progress() {
    use reqwest::header::{CACHE_CONTROL, ETAG, IF_NONE_MATCH};

    const LIBRARY: &str = "/api/pwa/library";
    let f = Fixture::new().await;
    let first = f.get(LIBRARY).send().await.unwrap();
    assert_eq!(first.status(), 200);
    assert_eq!(first.headers()[CACHE_CONTROL], "private, no-store");
    let etag = first.headers()[ETAG].clone();
    let data: Value = first.json().await.unwrap();
    let done = data["songs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == f.song)
        .unwrap();
    assert_eq!(
        done,
        &json!({
            "id": f.song, "title": "Rain Song", "status": "done", "message": null,
            "favorite": false, "folder_id": data["folders"]["folders"][0]["id"],
            "duration": 0.5, "bpm": 120.0, "has_audio": true
        })
    );
    let running = data["songs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["status"] == "running")
        .unwrap();
    f.state
        .db
        .progress(running["id"].as_str().unwrap(), "Rendering 42%")
        .unwrap();
    for _ in 0..2 {
        let response = f
            .get(LIBRARY)
            .header(IF_NONE_MATCH, &etag)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 304);
        assert_eq!(response.headers()[ETAG], etag);
        assert!(response.bytes().await.unwrap().is_empty());
    }
    let queue: Value = f
        .get("/api/queue")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(queue["running"][0]["message"], "Rendering 42%");

    let unauthenticated = f
        .http
        .get(format!("{}{LIBRARY}", f.base))
        .header(IF_NONE_MATCH, &etag)
        .send()
        .await
        .unwrap();
    assert_eq!(unauthenticated.status(), 401);
    let filter = format!("{LIBRARY}?favorites=true");
    let empty = f
        .get(&filter)
        .header(IF_NONE_MATCH, &etag)
        .send()
        .await
        .unwrap();
    assert_eq!(empty.status(), 200);
    assert_eq!(empty.json::<Value>().await.unwrap()["songs"], json!([]));

    let detail = format!("/api/songs/{}", f.song);
    let patched: Value = f
        .send(reqwest::Method::PATCH, &detail)
        .json(&json!({"favorite": true, "folder_id": null}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(patched["favorite"], true);
    assert!(patched["params"].is_object());
    assert_eq!(patched["url"], format!("/api/songs/{}/audio", f.song));
    let changed = f
        .get(LIBRARY)
        .header(IF_NONE_MATCH, &etag)
        .send()
        .await
        .unwrap();
    assert_eq!(changed.status(), 200);
    let etag = changed.headers()[ETAG].clone();
    assert_eq!(changed.json::<Value>().await.unwrap()["folders"]["none"], 1);

    let filtered: Value = f
        .get(&format!("{filter}&folder=none&q=piano"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(filtered["songs"].as_array().unwrap().len(), 1);
    assert_eq!(filtered["songs"][0]["id"], f.song);
    assert_eq!(filtered["songs"][0]["favorite"], true);
    assert_eq!(filtered["songs"][0]["folder_id"], Value::Null);

    let folder = data["folders"]["folders"][0]["id"].as_str().unwrap();
    f.state.db.folder_save(Some(folder), "Renamed").unwrap();
    let renamed = f
        .get(LIBRARY)
        .header(IF_NONE_MATCH, &etag)
        .send()
        .await
        .unwrap();
    assert_eq!(renamed.status(), 200);
    let etag = renamed.headers()[ETAG].clone();
    assert_eq!(
        renamed.json::<Value>().await.unwrap()["folders"]["folders"][0]["name"],
        "Renamed"
    );

    let added = f
        .state
        .db
        .enqueue(&GenerateRequest {
            prompt: "new".into(),
            ..Default::default()
        })
        .unwrap();
    let changed = f
        .get(LIBRARY)
        .header(IF_NONE_MATCH, &etag)
        .send()
        .await
        .unwrap();
    assert_eq!(changed.status(), 200);
    let data: Value = changed.json().await.unwrap();
    assert_eq!(data["songs"][0]["id"], added[0]);
    assert_eq!(data["songs"][0]["status"], "queued");
    assert_eq!(data["folders"]["all"], 3);
    let native: Value = f.get(&detail).send().await.unwrap().json().await.unwrap();
    assert_eq!(native, patched);
    f.state.phone_access.stop().await;
}

#[tokio::test]
async fn pwa_library_reference_payload_is_compact() {
    use reqwest::header::{ETAG, IF_NONE_MATCH};

    let f = Fixture::new().await;
    let metadata: Value = serde_json::from_str(include_str!(
        "../../../docs/qa/issue-54/2026-11-07/pipeline/metadata.json"
    ))
    .unwrap();
    let songs_dir = f.state.db.settings().unwrap().songs_dir;
    std::fs::write(Path::new(&songs_dir).join("reference.wav"), wav(958_720)).unwrap();
    {
        let mut con = f.state.db.lock();
        let tx = con.transaction().unwrap();
        tx.execute_batch("DELETE FROM main.songs; DELETE FROM folders;")
            .unwrap();
        let metadata_json = metadata.to_string();
        for i in 0..500 {
            let id = format!("{i:032x}");
            tx.execute(
                "INSERT INTO main.songs (id, group_id, created_at, finished_at, status, title, caption,
                                    lyrics, seed, params, result_meta, engine, file)
                 VALUES (?1, ?1, '2026-11-07T00:00:00Z', '2026-11-07T00:02:00Z', 'done', ?2, ?3,
                         ?4, 12345, '{\"duration\":120,\"bpm\":110}', ?5, 'acestep_cpp', 'reference.wav')",
                rusqlite::params![id, format!("Reference song {i:03}"), metadata["caption"].as_str(),
                    metadata["lyrics"].as_str(), metadata_json],
            ).unwrap();
        }
        tx.commit().unwrap();
    }
    let native = f
        .get("/api/songs")
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .bytes()
        .await
        .unwrap();
    let compact = f
        .get("/api/pwa/library")
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap();
    let etag = compact.headers()[ETAG].clone();
    let compact = compact.bytes().await.unwrap();
    let data: Value = serde_json::from_slice(&compact).unwrap();
    assert_eq!(data["songs"].as_array().unwrap().len(), 500);
    assert_eq!(data["songs"][0]["duration"], 119.84);
    assert!(!String::from_utf8_lossy(&compact).contains("audio_codes"));
    let detail: Value = f
        .get(&format!("/api/songs/{:032x}", 0))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        detail["result_meta"]["audio_codes"],
        metadata["audio_codes"]
    );
    let unchanged = f
        .get("/api/pwa/library")
        .header(IF_NONE_MATCH, etag)
        .send()
        .await
        .unwrap();
    assert_eq!(unchanged.status(), 304);
    let unchanged = unchanged.bytes().await.unwrap();
    println!(
        "500 songs, uncompressed HTTP body bytes: native={}, PWA={}, unchanged={}",
        native.len(),
        compact.len(),
        unchanged.len()
    );
    assert!(compact.len() < native.len() / 20);
    assert!(unchanged.is_empty());
    f.state.phone_access.stop().await;
}

#[tokio::test]
async fn requests_need_the_current_key_and_stay_inside_the_api() {
    let f = Fixture::new().await;
    let url = format!("{}/api/songs", f.base);
    let missing = f
        .http
        .get(&url)
        .header("X-Lang", "de")
        .send()
        .await
        .unwrap();
    assert_eq!(missing.status(), 401);
    let body: Value = missing.json().await.unwrap();
    assert_eq!(body["detail"], "Zugangsschlüssel fehlt oder ist falsch.");
    let wrong = f
        .http
        .get(&url)
        .header(AUTHORIZATION, "Bearer wrong")
        .send()
        .await
        .unwrap();
    assert_eq!(wrong.status(), 401);
    assert_eq!(
        wrong.json::<Value>().await.unwrap()["detail"],
        "Access key missing or wrong."
    );
    assert_eq!(f.get("/api/songs").send().await.unwrap().status(), 200);
    for path in [
        "/api/remote",
        "/api/shutdown",
        "/api/update/apply",
        "/",
        "/index.html",
    ] {
        let response = f.get(path).send().await.unwrap();
        assert_eq!(response.status(), 403, "{path}");
        assert!(response.json::<Value>().await.unwrap()["detail"]
            .as_str()
            .unwrap()
            .contains("phone access"));
    }
    let settings = f
        .send(reqwest::Method::PUT, "/api/settings")
        .send()
        .await
        .unwrap();
    assert_eq!(settings.status(), 403);
    let unknown = f.get("/api/nothing").send().await.unwrap();
    assert_eq!(unknown.status(), 404);
    assert_eq!(
        unknown.json::<Value>().await.unwrap()["detail"],
        "Not Found"
    );
    // Rotating the key locks out the previous one immediately.
    let old = f.token();
    let rotated = set(&f.state, Arc::new(|| {}), None, true, 0).await.unwrap();
    assert_ne!(rotated.token, old);
    assert!(rotated.enabled);
    let stale = f
        .http
        .get(&url)
        .header(AUTHORIZATION, format!("Bearer {old}"))
        .send()
        .await
        .unwrap();
    assert_eq!(stale.status(), 401);
    assert_eq!(f.get("/api/songs").send().await.unwrap().status(), 200);
    f.state.phone_access.stop().await;
}

#[tokio::test]
async fn library_json_matches_the_web_app_contract() {
    let f = Fixture::new().await;
    let songs: Vec<Value> = f
        .get("/api/songs")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(songs.len(), 2);
    let done = songs.iter().find(|s| s["id"] == f.song.as_str()).unwrap();
    assert_eq!(done["status"], "done");
    assert_eq!(done["title"], "Rain Song");
    assert_eq!(done["caption"], "warm piano");
    assert_eq!(done["favorite"], false);
    assert_eq!(done["letter"], "A");
    assert_eq!(done["url"], format!("/api/songs/{}/audio", f.song));
    assert!(done["folder_id"].is_string());
    assert!(done["created_at"].is_string());
    assert!(done.get("path").is_none());
    assert_eq!(done["result_meta"]["bpm"], 120.0);
    assert_eq!(done["result_meta"]["keyscale"], "C major");
    assert_eq!(done["result_meta"]["vocal_language"], "en");
    assert_eq!(done["result_meta"]["duration"], 0.5);
    let queued = songs.iter().find(|s| s["id"] != f.song.as_str()).unwrap();
    assert_eq!(queued["status"], "running");
    assert!(queued["url"].is_null());
    assert_eq!(queued["letter"], "B");

    let folders: Value = f
        .get("/api/folders")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(folders["all"], 2);
    assert_eq!(folders["none"], 0);
    assert_eq!(folders["folders"][0]["name"], "Demos");
    assert_eq!(folders["folders"][0]["count"], 2);
    let folder = folders["folders"][0]["id"].as_str().unwrap().to_string();
    let filtered: Vec<Value> = f
        .get(&format!("/api/songs?folder={folder}&q=piano"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(filtered.len(), 2);
    let none: Vec<Value> = f
        .get("/api/songs?folder=none")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(none.is_empty());

    let queue: Value = f
        .get("/api/queue")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(queue["queued"], 0);
    assert_eq!(queue["running"].as_array().unwrap().len(), 1);
    assert_eq!(queue["running"][0]["caption"], "warm piano");
    assert!(queue["running"][0]["id"].is_string());

    // Favorite, move to a new folder, then back to unsorted with an explicit null.
    let favorite: Value = f
        .send(reqwest::Method::PATCH, &format!("/api/songs/{}", f.song))
        .json(&json!({"favorite":true}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(favorite["favorite"], true);
    let favorites: Vec<Value> = f
        .get("/api/songs?favorites=true")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(favorites.len(), 1);
    let created: Value = f
        .send(reqwest::Method::POST, "/api/folders")
        .json(&json!({"name":"  Phone  "}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(created["name"], "Phone");
    let moved: Value = f
        .send(reqwest::Method::PATCH, &format!("/api/songs/{}", f.song))
        .json(&json!({"folder_id":created["id"]}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(moved["folder_id"], created["id"]);
    let unsorted: Value = f
        .send(reqwest::Method::PATCH, &format!("/api/songs/{}", f.song))
        .json(&json!({"folder_id":null}))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert!(unsorted["folder_id"].is_null());
    assert_eq!(unsorted["favorite"], true);
    let empty = f
        .send(reqwest::Method::POST, "/api/folders")
        .json(&json!({"name":" "}))
        .send()
        .await
        .unwrap();
    assert_eq!(empty.status(), 422);
    let missing = f
        .send(reqwest::Method::PATCH, "/api/songs/missing")
        .json(&json!({"favorite":true}))
        .send()
        .await
        .unwrap();
    assert_eq!(missing.status(), 404);
    assert!(f.changes.load(Ordering::SeqCst) >= 4);
    f.state.phone_access.stop().await;
}

#[tokio::test]
async fn audio_streams_with_ranges_and_downloads_as_attachment() {
    let f = Fixture::new().await;
    let path = format!("/api/songs/{}/audio", f.song);
    let len = f.audio.len();
    let whole = f.get(&path).send().await.unwrap();
    assert_eq!(whole.status(), 200);
    assert_eq!(whole.headers()["accept-ranges"], "bytes");
    assert_eq!(whole.headers()["content-type"], "audio/wav");
    assert_eq!(whole.bytes().await.unwrap().as_ref(), f.audio.as_slice());

    let part = f
        .get(&path)
        .header(RANGE, "bytes=0-99")
        .send()
        .await
        .unwrap();
    assert_eq!(part.status(), 206);
    assert_eq!(part.headers()[CONTENT_RANGE], format!("bytes 0-99/{len}"));
    assert_eq!(part.headers()["content-length"], "100");
    assert_eq!(part.bytes().await.unwrap().as_ref(), &f.audio[..100]);

    let tail = f
        .get(&path)
        .header(RANGE, "bytes=-10")
        .send()
        .await
        .unwrap();
    assert_eq!(tail.status(), 206);
    assert_eq!(tail.bytes().await.unwrap().as_ref(), &f.audio[len - 10..]);
    let open = f
        .get(&path)
        .header(RANGE, "bytes=8000-")
        .send()
        .await
        .unwrap();
    assert_eq!(open.status(), 206);
    assert_eq!(open.bytes().await.unwrap().as_ref(), &f.audio[8000..]);
    let outside = f
        .get(&path)
        .header(RANGE, format!("bytes={len}-"))
        .send()
        .await
        .unwrap();
    assert_eq!(outside.status(), 416);
    assert_eq!(outside.headers()[CONTENT_RANGE], format!("bytes */{len}"));

    let download = f
        .get(&format!("{path}?download=true"))
        .send()
        .await
        .unwrap();
    assert_eq!(download.status(), 200);
    let seed = f.state.db.song(&f.song).unwrap().seed;
    assert_eq!(
        download.headers()[CONTENT_DISPOSITION].to_str().unwrap(),
        format!(
            "attachment; filename=\"Rain_Song_{seed}.wav\"; filename*=UTF-8''Rain_Song_{seed}.wav"
        )
    );
    assert_eq!(download.bytes().await.unwrap().len(), len);

    let queue: Value = f
        .get("/api/queue")
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(queue["audio_export"]["default_format"], "wav");
    assert!(queue["audio_export"]["formats"]
        .as_array()
        .unwrap()
        .contains(&json!("wav")));
    let explicit = f
        .get(&format!("{path}?download=true&format=wav"))
        .send()
        .await
        .unwrap();
    assert_eq!(explicit.status(), 200);
    assert_eq!(explicit.headers()["content-type"], "audio/wav");
    assert_eq!(explicit.bytes().await.unwrap().as_ref(), f.audio.as_slice());
    let invalid = f
        .get(&format!("{path}?download=true&format=unknown"))
        .send()
        .await
        .unwrap();
    assert!(invalid.status().is_client_error());

    let songs = f.state.db.songs(&SongFilter::default()).unwrap();
    let running = songs.iter().find(|s| s.id != f.song).unwrap();
    let pending = f
        .get(&format!("/api/songs/{}/audio", running.id))
        .send()
        .await
        .unwrap();
    assert_eq!(pending.status(), 404);
    f.state.phone_access.stop().await;
}

#[tokio::test]
async fn midi_is_downloadable_through_its_own_authenticated_route() {
    let f = Fixture::new().await;
    let db = &f.state.db;
    let id = db
        .enqueue(&GenerateRequest {
            model_selection: Some(crate::catalog::Selection {
                provider: "text2midi".into(),
                synthesis: "text2midi".into(),
                language: "flan-t5-base".into(),
            }),
            prompt: "A piano melody".into(),
            ..Default::default()
        })
        .unwrap()
        .remove(0);
    let endpoint = format!("/api/songs/{id}/midi");
    let card = async || {
        let value: Value = f
            .get("/api/pwa/library")
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        value["songs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|song| song["id"] == id)
            .unwrap()
            .clone()
    };
    let queued = card().await;
    assert_eq!(queued["output_kind"], "midi");
    assert_eq!(queued["has_midi"], false);
    assert_eq!(f.get(&endpoint).send().await.unwrap().status(), 404);

    assert_eq!(db.claim_next().unwrap().unwrap().0, id);
    let path = Path::new(&db.settings().unwrap().songs_dir).join("composition.mid");
    std::fs::write(&path, b"MThd fixture").unwrap();
    assert!(db
        .finish_output(
            &id,
            "composition.mid",
            &json!({}),
            "text2midi",
            OutputKind::Midi
        )
        .unwrap());
    let done = card().await;
    assert_eq!(done["has_midi"], true);
    assert_eq!(done["has_audio"], false);
    assert!(done["duration"].is_null());
    assert_eq!(
        f.http
            .get(format!("{}{endpoint}", f.base))
            .send()
            .await
            .unwrap()
            .status(),
        401
    );
    let details: Value = f
        .get(&format!("/api/songs/{id}"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(details["midi_url"], endpoint);
    assert!(details["url"].is_null());
    assert_eq!(
        f.get(&format!("/api/songs/{id}/audio?download=true"))
            .send()
            .await
            .unwrap()
            .status(),
        404
    );
    let midi = f.get(&endpoint).send().await.unwrap();
    assert_eq!(midi.status(), 200);
    assert_eq!(midi.headers()["content-type"], "audio/midi");
    assert!(midi.headers()[CONTENT_DISPOSITION]
        .to_str()
        .unwrap()
        .ends_with(".mid"));
    assert_eq!(midi.bytes().await.unwrap().as_ref(), b"MThd fixture");
    std::fs::remove_file(path).unwrap();
    assert_eq!(card().await["has_midi"], false);
    assert_eq!(f.get(&endpoint).send().await.unwrap().status(), 404);
    f.state.phone_access.stop().await;
}

#[tokio::test]
async fn a_song_in_the_trash_is_out_of_reach_until_it_is_restored() {
    let f = Fixture::new().await;
    let audio = format!("/api/songs/{}/audio", f.song);
    assert_eq!(f.get(&audio).send().await.unwrap().status(), 200);
    f.state.db.trash_song(&f.song).unwrap();
    for path in ["/api/songs", "/api/pwa/library"] {
        let answer = f.get(path).send().await.unwrap();
        assert!(!answer.text().await.unwrap().contains(&f.song), "{path}");
    }
    for path in [format!("/api/songs/{}", f.song), audio.clone()] {
        let status = f.get(&path).send().await.unwrap().status();
        assert!(status.is_client_error(), "{path}: {status}");
    }
    f.state.db.restore_song(&f.song).unwrap();
    assert_eq!(f.get(&audio).send().await.unwrap().status(), 200);
    f.state.phone_access.stop().await;
}

#[tokio::test]
async fn profile_and_generation_cancellation_are_authenticated() {
    let f = Fixture::new().await;
    let profile_path = "/api/generation-profile";
    let unauthorized = f
        .http
        .get(format!("{}{profile_path}", f.base))
        .send()
        .await
        .unwrap();
    assert_eq!(unauthorized.status(), 401);
    let profile = f.get(profile_path).send().await.unwrap();
    assert_eq!(profile.status(), 200);
    let profile: Value = profile.json().await.unwrap();
    assert_eq!(profile["selection"]["provider"], "ace-step");
    assert_eq!(profile["capabilities"]["analysis"], true);
    assert_eq!(profile["available"], false);
    let pending = f
        .state
        .db
        .songs(&SongFilter::default())
        .unwrap()
        .into_iter()
        .find(|song| song.id != f.song)
        .unwrap();
    let cancel_path = format!("/api/songs/{}/cancel", pending.id);
    let unauthorized = f
        .http
        .post(format!("{}{cancel_path}", f.base))
        .send()
        .await
        .unwrap();
    assert_eq!(unauthorized.status(), 401);
    for expected in [true, false] {
        let response = f
            .send(reqwest::Method::POST, &cancel_path)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status(), 200);
        assert_eq!(
            response.json::<Value>().await.unwrap()["cancelled"],
            expected
        );
    }
    assert_eq!(f.state.db.song(&pending.id).unwrap().status, "cancelled");
    assert_eq!(f.state.db.song(&f.song).unwrap().status, "done");
    assert_eq!(f.changes.load(Ordering::SeqCst), 1);
    f.state.phone_access.stop().await;
}

#[tokio::test]
async fn generation_and_analysis_report_desktop_errors_as_json() {
    let f = Fixture::new().await;
    // Model setup is incomplete in the fixture, so admission refuses with the desktop message.
    let refused = f
        .send(reqwest::Method::POST, "/api/generate")
        .json(&json!({"prompt":"piano","bpm":0.0,"duration":90.0,"variants":2,"inference_steps":80,"lm_temperature":0.85,"vocal_language":"en","folder_id":null}))
        .send()
        .await
        .unwrap();
    assert_eq!(refused.status(), 400);
    assert!(refused.json::<Value>().await.unwrap()["detail"]
        .as_str()
        .unwrap()
        .contains("model setup"));
    let invalid = f
        .send(reqwest::Method::POST, "/api/generate")
        .body("not json")
        .send()
        .await
        .unwrap();
    assert_eq!(invalid.status(), 422);
    let negative = f
        .send(reqwest::Method::POST, "/api/generate")
        .json(&json!({"prompt":"piano","bpm":-1}))
        .send()
        .await
        .unwrap();
    assert_eq!(negative.status(), 422);

    let form = reqwest::multipart::Form::new().part(
        "audio",
        reqwest::multipart::Part::bytes(wav(100)).file_name("Aufnahme.wav"),
    );
    let analysis = f
        .send(reqwest::Method::POST, "/api/analyze")
        .multipart(form)
        .send()
        .await
        .unwrap();
    assert_eq!(analysis.status(), 400);
    assert_eq!(
        analysis.json::<Value>().await.unwrap()["detail"],
        "Complete model setup first"
    );
    let undecodable = f
        .send(reqwest::Method::POST, "/api/analyze")
        .multipart(reqwest::multipart::Form::new().part(
            "audio",
            reqwest::multipart::Part::bytes(wav(100)).file_name("Sprachmemo.opus"),
        ))
        .send()
        .await
        .unwrap();
    assert_eq!(undecodable.status(), 400);
    assert_eq!(
        undecodable.json::<Value>().await.unwrap()["detail"],
        "Only WAV, MP3, FLAC, M4A (AAC-LC or ALAC), Ogg Vorbis and AIFF (PCM) files can be analyzed."
    );
    let empty = f
        .send(reqwest::Method::POST, "/api/analyze")
        .multipart(reqwest::multipart::Form::new().text("other", "x"))
        .send()
        .await
        .unwrap();
    assert_eq!(empty.status(), 422);
    f.state.phone_access.stop().await;
}

#[test]
fn phone_requests_map_onto_desktop_generation() {
    let phone: PhoneGeneration = serde_json::from_value(json!({
        "prompt":"piano","style":"jazz","lyrics":"","instrumental":false,"title":"",
        "duration":900.0,"ignore_recommended_duration":true,"bpm":121.6,"keyscale":"","timesignature":"","inference_steps":80,
        "lm_temperature":0.85,"vocal_language":"en","variants":2,"folder_id":""
    }))
    .unwrap();
    let request = phone.request("group".into()).unwrap();
    assert_eq!(request.duration, 900.0);
    assert!(request.ignore_recommended_duration);
    assert_eq!(request.bpm, 122);
    assert_eq!(request.inference_steps, 80);
    assert_eq!(request.variants, 2);
    assert_eq!(request.seed, -1);
    assert!(request.keep_caption);
    assert!(!request.instrumental);
    assert_eq!(request.lyrics, "");
    assert_eq!(request.group_id.as_deref(), Some("group"));
    assert_eq!(request.folder_id, None);
    assert!(request.model_selection.is_none());
    let defaults: PhoneGeneration = serde_json::from_value(json!({"prompt":"x"})).unwrap();
    assert!(defaults.instrumental);
    assert!(!defaults.ignore_recommended_duration);
    assert!(PhoneGeneration {
        bpm: f64::NAN,
        ..Default::default()
    }
    .request("g".into())
    .is_err());

    let clip: PhoneGeneration =
        serde_json::from_value(json!({"prompt":"drums","bars":2,"bpm":124})).unwrap();
    let clip = clip.request("g".into()).unwrap();
    assert_eq!((clip.bars, clip.bpm), (Some(2), 124));
    assert!(PhoneGeneration {
        bars: Some(2),
        bpm: 124.2,
        ..Default::default()
    }
    .request("g".into())
    .is_err());
}

#[test]
fn cpu_iterations_follow_the_desktop_setting_without_a_dialog() {
    use CpuIterationBehavior::*;
    assert_eq!(cpu_steps(Backend::Gpu, Ask, 80, 50), 80);
    assert_eq!(cpu_steps(Backend::Cpu, Ask, 80, 50), 30);
    assert_eq!(cpu_steps(Backend::Unknown, Limit30, 80, 50), 30);
    assert_eq!(cpu_steps(Backend::Cpu, Continue, 80, 50), 80);
    assert_eq!(cpu_steps(Backend::Cpu, Ask, 20, 50), 20);
    assert_eq!(cpu_steps(Backend::Cpu, Ask, 0, 50), 30);
    assert_eq!(cpu_steps(Backend::Cpu, Ask, 0, 8), 0);
}

#[test]
fn ranges_follow_rfc_7233() {
    assert_eq!(byte_range(None, 100), None);
    assert_eq!(byte_range(Some("bytes=0-99"), 1000), Some(Ok((0, 99))));
    assert_eq!(byte_range(Some("bytes=10-"), 100), Some(Ok((10, 99))));
    assert_eq!(byte_range(Some("bytes=90-500"), 100), Some(Ok((90, 99))));
    assert_eq!(byte_range(Some("bytes=-20"), 100), Some(Ok((80, 99))));
    assert_eq!(byte_range(Some("bytes=-500"), 100), Some(Ok((0, 99))));
    assert_eq!(byte_range(Some("bytes=100-"), 100), Some(Err(())));
    assert_eq!(byte_range(Some("bytes=5-1"), 100), Some(Err(())));
    assert_eq!(byte_range(Some("bytes=-0"), 100), Some(Err(())));
    assert_eq!(byte_range(Some("bytes=0-1,5-6"), 100), None);
    assert_eq!(byte_range(Some("items=0-1"), 100), None);
}

#[test]
fn keys_and_filenames_are_safe() {
    let a = new_token();
    assert_eq!(a.len(), 24);
    assert!(a
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
    assert_ne!(a, new_token());
    assert!(same_secret(b"Bearer x", b"Bearer x"));
    assert!(!same_secret(b"Bearer x", b"Bearer y"));
    assert!(!same_secret(b"", b"Bearer y"));
    assert_eq!(
        attachment("Größe_1.wav"),
        "attachment; filename=\"Gr__e_1.wav\"; filename*=UTF-8''Gr%C3%B6%C3%9Fe_1.wav"
    );
    for address in addresses(PORT) {
        assert!(address.starts_with("http://") && address.ends_with(":8767"));
        assert!(!address.contains("127.0.0."));
    }
}

#[tokio::test]
async fn switch_persists_and_reports_a_busy_port() {
    let root = tempfile::tempdir().unwrap();
    let state = Arc::new(AppState::new(
        Database::open(root.path()).unwrap(),
        root.path().join("resources"),
    ));
    let off = status(&state).await.unwrap();
    assert!(!off.enabled);
    assert_eq!(off.port, PORT);
    assert_eq!(off.token, "");
    assert!(!enabled(&state).unwrap());

    let on = set(&state, Arc::new(|| {}), Some(true), false, 0)
        .await
        .unwrap();
    assert!(on.enabled);
    assert_eq!(on.token.len(), 24);
    assert!(enabled(&state).unwrap());
    let url = format!("https://127.0.0.1:{}/api/queue", on.web_port);
    let http = tls_tests::trusted_client(&state);
    assert_eq!(
        http.get(&url)
            .bearer_auth(&on.token)
            .send()
            .await
            .unwrap()
            .status(),
        200
    );
    // Switching on again keeps the running listener and key.
    let again = set(&state, Arc::new(|| {}), Some(true), false, 0)
        .await
        .unwrap();
    assert_eq!(
        (again.port, again.token.as_str()),
        (on.port, on.token.as_str())
    );

    let off = set(&state, Arc::new(|| {}), Some(false), false, 0)
        .await
        .unwrap();
    assert!(!off.enabled);
    assert_eq!(off.token, on.token);
    assert!(!enabled(&state).unwrap());
    assert!(http.get(&url).bearer_auth(&on.token).send().await.is_err());

    let occupied = std::net::TcpListener::bind(("0.0.0.0", 0)).unwrap();
    let port = occupied.local_addr().unwrap().port();
    let busy = set(&state, Arc::new(|| {}), Some(true), false, port).await;
    assert_eq!(busy.unwrap_err().to_string(), "phone_access_port_busy");
    assert!(!enabled(&state).unwrap());
    assert!(!status(&state).await.unwrap().enabled);
    drop(occupied);
}

#[tokio::test]
async fn web_pairing_serves_only_public_assets_and_certificate() {
    let f = Fixture::new().await;
    for base in [&f.onboarding, &f.base] {
        let shell = f.http.get(format!("{base}/mobile/")).send().await.unwrap();
        assert_eq!(shell.status(), 200);
        assert_eq!(shell.headers()["referrer-policy"], "no-referrer");
        let html = shell.text().await.unwrap();
        assert!(html.contains("manifest.webmanifest"));
        assert!(!html.contains(&f.token()));
    }
    let response = f
        .http
        .get(format!("{}/mobile/connection.json", f.onboarding))
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["cache-control"], "no-store");
    let info: Value = response.json().await.unwrap();
    assert_eq!(info["certificate_url"], "/mobile-ca.crt");
    assert_eq!(info["profile_url"], "/mobile-ca.mobileconfig");
    assert!(info["secure_addresses"][0]
        .as_str()
        .unwrap()
        .starts_with("https://"));
    assert!(!info.to_string().contains(&f.token()));
    assert!(info.get("token").is_none());
    let cert = f
        .http
        .get(format!("{}/mobile-ca.crt", f.onboarding))
        .send()
        .await
        .unwrap();
    assert_eq!(cert.status(), 200);
    assert_eq!(cert.headers()["content-type"], "application/x-x509-ca-cert");
    assert_eq!(
        cert.bytes().await.unwrap().as_ref(),
        certificate(&f.state).unwrap()
    );
    let profile_url = format!("{}/mobile-ca.mobileconfig", f.onboarding);
    let response = f.http.get(&profile_url).send().await.unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(
        response.headers()["content-type"],
        "application/x-apple-aspen-config"
    );
    assert_eq!(response.headers()["cache-control"], "no-store");
    let profile = response.text().await.unwrap();
    use base64::Engine;
    let der = base64::engine::general_purpose::STANDARD.encode(certificate(&f.state).unwrap());
    assert!(profile.contains(&format!("<data>{der}</data>")));
    assert!(profile.contains("<string>com.apple.security.root</string>"));
    assert!(!profile.contains(&f.token()));
    assert!(!profile.contains("PRIVATE KEY"));
    assert_eq!(
        f.http
            .get(profile_url)
            .send()
            .await
            .unwrap()
            .text()
            .await
            .unwrap(),
        profile
    );
    for path in [
        "/mobile/authority-key.pem",
        "/mobile/connection.json.bak",
        "/mobile/engine/ace-server",
    ] {
        assert_eq!(
            f.http
                .get(format!("{}{path}", f.onboarding))
                .send()
                .await
                .unwrap()
                .status(),
            404
        );
    }
    // Both APIs are available only over HTTPS, even if the HTTP client has the key.
    for path in ["/api/songs", "/api/pwa/library"] {
        let plain = f
            .http
            .get(format!("{}{path}", f.onboarding))
            .bearer_auth(f.token())
            .send()
            .await
            .unwrap();
        assert_eq!(plain.status(), 404);
        assert!(!plain.headers().contains_key("location"));
    }
    // A query parameter does not authenticate on HTTPS.
    assert_eq!(
        f.http
            .get(format!("{}/api/songs?token={}", f.base, f.token()))
            .send()
            .await
            .unwrap()
            .status(),
        401
    );
    f.state.phone_access.stop().await;
}

#[tokio::test]
async fn switching_off_cancels_an_incomplete_upload() {
    let f = Fixture::new().await;
    let mut connection = f.tls_connection().await;
    connection
        .write_all(
            format!(
                "POST /api/analyze HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {}\r\nContent-Type: multipart/form-data; boundary=upload\r\nContent-Length: 1048576\r\nExpect: 100-continue\r\n\r\n",
                f.token()
            )
            .as_bytes(),
        )
        .await
        .unwrap();
    // Hyper sends this only once the authenticated handler starts reading the body.
    let mut interim = [0; b"HTTP/1.1 100 Continue\r\n\r\n".len()];
    timeout(Duration::from_secs(2), connection.read_exact(&mut interim))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(&interim, b"HTTP/1.1 100 Continue\r\n\r\n");

    // No body is sent: shutdown must cancel this request, not wait for the phone.
    let off = timeout(
        Duration::from_secs(2),
        set(&f.state, Arc::new(|| {}), Some(false), false, 0),
    )
    .await
    .expect("an unfinished upload must not hold shutdown open")
    .unwrap();
    assert!(!off.enabled);
    let mut response = Vec::new();
    let result = timeout(
        Duration::from_secs(2),
        connection.read_to_end(&mut response),
    )
    .await
    .expect("the upload connection must close");
    if let Err(error) = result {
        assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
    }
    assert!(response.starts_with(b"HTTP/1.1 503"));
    assert_eq!(f.changes.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn switching_off_interrupts_a_download_and_can_be_enabled_again() {
    let f = Fixture::new().await;
    let song = f.state.db.song(&f.song).unwrap();
    // A sparse file larger than socket buffers keeps the response in flight without
    // allocating a large fixture or relying on sleeps or network timing.
    let length = 64 * 1024 * 1024;
    std::fs::OpenOptions::new()
        .write(true)
        .open(song.path.as_ref().unwrap())
        .unwrap()
        .set_len(length)
        .unwrap();
    let mut connection = f.tls_connection().await;
    connection
        .write_all(
            format!(
                "GET /api/songs/{}/audio HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer {}\r\nConnection: close\r\n\r\n",
                f.song,
                f.token()
            )
            .as_bytes(),
        )
        .await
        .unwrap();
    let headers = timeout(Duration::from_secs(2), async {
        let mut headers = Vec::new();
        while !headers.ends_with(b"\r\n\r\n") {
            headers.push(connection.read_u8().await.unwrap());
            assert!(headers.len() < 4096);
        }
        headers
    })
    .await
    .unwrap();
    assert!(headers.starts_with(b"HTTP/1.1 200"));
    assert!(String::from_utf8(headers)
        .unwrap()
        .contains(&format!("content-length: {length}")));

    let cancelled = f
        .state
        .phone_access
        .server
        .lock()
        .await
        .as_ref()
        .unwrap()
        .stop
        .clone();
    let state = f.state.clone();
    let switch =
        tokio::spawn(async move { set(&state, Arc::new(|| {}), Some(false), false, 0).await });
    cancelled.cancelled().await;
    let mut received = Vec::new();
    let result = timeout(
        Duration::from_secs(2),
        connection.read_to_end(&mut received),
    )
    .await
    .expect("the download connection must close after switching off");
    // Depending on the platform Hyper's truncated response ends with EOF or a reset.
    if let Err(error) = result {
        assert!(matches!(
            error.kind(),
            std::io::ErrorKind::ConnectionReset | std::io::ErrorKind::UnexpectedEof
        ));
    }
    assert!(
        (received.len() as u64) < length,
        "the download continued after switching off"
    );
    assert!(!switch.await.unwrap().unwrap().enabled);
    assert!(!enabled(&f.state).unwrap());

    let on = set(&f.state, Arc::new(|| {}), Some(true), false, 0)
        .await
        .unwrap();
    assert!(on.enabled);
    assert_eq!(on.token, f.token());
    let response = f
        .http
        .get(format!("https://127.0.0.1:{}/api/queue", on.web_port))
        .bearer_auth(&on.token)
        .send()
        .await
        .unwrap();
    assert_eq!(response.status(), 200);
    // Turning off external access did not cancel the previously queued desktop work.
    assert_eq!(
        response.json::<Value>().await.unwrap()["running"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    f.state.phone_access.stop().await;
}

#[tokio::test]
async fn separation_endpoints_share_pairing_and_do_not_return_hub_credentials() {
    let fixture = Fixture::new().await;
    crate::hugging_face_token::set(&fixture.state.db.root, Some("hf_separation_test-token"))
        .unwrap();
    let denied = fixture
        .http
        .get(format!("{}/api/stems/models", fixture.base))
        .send()
        .await
        .unwrap();
    assert_eq!(denied.status(), StatusCode::UNAUTHORIZED);
    let response = fixture.get("/api/stems/models").send().await.unwrap();
    assert!(response.status().is_success());
    let body = response.text().await.unwrap();
    assert!(!body.contains("hf_separation_test-token"));
    let models: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(models["models"][0]["id"], "htdemucs");
    assert_eq!(models["models"][1]["id"], "htdemucs-6s");
    let response = fixture
        .get("/api/stems/jobs/not-a-project/audio/original")
        .send()
        .await
        .unwrap();
    assert!(!response.status().is_success());
    fixture.state.phone_access.stop().await;
}
