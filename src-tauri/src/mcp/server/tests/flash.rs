//! ACE Music v1 Flash over MCP: the license gate of the studio and its options.
use super::*;
use crate::{
    catalog,
    flash::{consent, gates, gates::macos::ready_except_for_license},
};

struct Flash {
    root: tempfile::TempDir,
    server: MusicServer<tauri::test::MockRuntime>,
    failed: String,
}

impl Flash {
    /// A library with one failed song that had replaced the end of an earlier one.
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let state = ready_except_for_license(root.path());
        let selection = gates::profile().selection;
        let request: GenerateRequest = serde_json::from_value(json!({
            "model_selection": selection, "prompt": "Warm jazz", "instrumental": true,
            "duration": 30, "flash": {"bpm": 90}
        }))
        .unwrap();
        let profile = catalog::generation_profile(&selection).unwrap();
        let failed = state.db.enqueue_prepared(&request, Some(&profile)).unwrap();
        let failed = failed[0].clone();
        state.db.claim_next().unwrap();
        state.db.fail(&failed, "stopped").unwrap();
        let app = tauri::test::mock_app();
        let server = MusicServer::new(Arc::new(state), app.handle().clone());
        Self {
            root,
            server,
            failed,
        }
    }

    async fn call(&self, name: &str, args: Value) -> Result<Value, String> {
        let result = serde_json::to_value(self.server.invoke(name, args).await.unwrap()).unwrap();
        match result["isError"] == true {
            true => Err(result["content"][0]["text"].as_str().unwrap().into()),
            false => Ok(result["structuredContent"]["result"].clone()),
        }
    }

    /// Every tool that could generate with Flash, choose it or download its weights.
    fn requests(&self) -> [(&'static str, Value); 5] {
        let selection = json!(gates::profile().selection);
        [
            (
                "generate_music",
                json!({"model_selection": selection, "prompt": "Warm jazz",
                    "instrumental": true, "duration": 30}),
            ),
            ("generate_music", json!({"source_song_id": self.failed})),
            ("retry_song", json!({"id": self.failed})),
            ("set_models", json!({"selection": selection})),
            (
                "set_models",
                json!({"selection": selection, "download_missing": true}),
            ),
        ]
    }

    fn song(&self, result: &Value) -> crate::types::Song {
        let id = result["ids"][0].as_str().unwrap();
        self.server.state.db.song(id).unwrap()
    }
}

#[tokio::test]
async fn without_consent_every_tool_points_to_the_desktop_dialog() {
    let flash = Flash::new();
    for (name, args) in flash.requests() {
        let refused = flash.call(name, args.clone()).await.unwrap_err();
        assert_eq!(refused, consent::REMOTE_HINT, "{name} {args}");
    }
    let songs = flash.call("list_songs", json!({})).await.unwrap();
    assert_eq!(songs["total"], 1);
    assert_eq!(songs["songs"][0]["status"], "error");
    let operations = flash.call("get_operations", json!({})).await.unwrap();
    assert_eq!(operations["operations"], json!([]));
    assert!(consent::ensure(crate::flash::PROVIDER, flash.root.path()).is_err());
}

#[tokio::test]
async fn with_consent_songs_are_queued_with_their_options() {
    let flash = Flash::new();
    consent::accept_for_test(flash.root.path());
    for (name, args) in &flash.requests()[..4] {
        flash.call(name, args.clone()).await.expect(name);
    }
    let options = json!({"language": "de", "bpm": 96.0, "keyscale": "A minor",
        "timesignature": "3", "score": "X:1\nK:Am\nABcd|", "sampler": "euler"});
    let request = json!({"prompt": "Warm jazz", "lyrics": "[verse]\nHallo", "duration": 45,
        "inference_steps": 32, "flash": options});
    let queued = flash.call("generate_music", request).await.unwrap();
    let song = flash.song(&queued);
    assert_eq!(song.params["flash"], options);
    assert_eq!(song.params["inference_steps"], 32);
    assert_eq!(song.params["duration"], 45.0);
    let installed = flash
        .call("list_models", json!({"view": "installed"}))
        .await;
    assert_eq!(installed.unwrap()["profiles"][0]["available"], true);
}

#[tokio::test]
async fn options_are_checked_like_in_the_studio() {
    let flash = Flash::new();
    consent::accept_for_test(flash.root.path());
    for (options, reason) in [
        (json!({"bpm": 301}), "/flash/bpm"),
        (json!({"tempo": 90}), "/flash"),
        (json!({"score": "no music"}), "flash_invalid_score"),
        (
            json!({"retake": {"song_id": flash.failed, "seconds": 5}}),
            "flash_invalid_retake",
        ),
        (
            json!({"retake": {"song_id": "", "seconds": 5}}),
            "Song not found",
        ),
    ] {
        let request = json!({"prompt": "Warm jazz", "instrumental": true, "flash": options});
        let refused = flash.call("generate_music", request).await.unwrap_err();
        assert!(refused.contains(reason), "{refused}");
    }
}

#[tokio::test]
async fn variants_of_a_continued_song_start_over() {
    let flash = Flash::new();
    consent::accept_for_test(flash.root.path());
    let continued = json!({"bpm": 90.0, "retake": {"song_id": "earlier", "seconds": 5.0}});
    flash
        .server
        .state
        .db
        .lock()
        .execute(
            "UPDATE songs SET params=json_set(params,'$.flash',json(?1)) WHERE id=?2",
            [&continued.to_string(), &flash.failed],
        )
        .unwrap();
    let variant = json!({"source_song_id": flash.failed});
    let queued = flash.call("generate_music", variant).await.unwrap();
    assert_eq!(flash.song(&queued).params["flash"], json!({"bpm": 90.0}));
}
