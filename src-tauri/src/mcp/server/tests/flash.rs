//! ACE Music v1 Flash over MCP: the license gate of the studio and its options.
use super::*;
use crate::{
    catalog,
    flash::{consent, gates, gates::macos::ready_except_for_license},
};

struct Flash {
    root: tempfile::TempDir,
    server: MusicServer<tauri::test::MockRuntime>,
    finished: String,
    failed: String,
}

impl Flash {
    /// A library with one finished and one failed song.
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
        let start = || {
            let ids = state.db.enqueue_prepared(&request, Some(&profile)).unwrap();
            state.db.claim_next().unwrap();
            ids[0].clone()
        };
        let finished = start();
        let meta = json!({"duration": 30.0, "flash": {"draft": false, "music": "m"}});
        state.db.finish(&finished, "song.wav", &meta).unwrap();
        let failed = start();
        state.db.fail(&failed, "stopped").unwrap();
        let app = tauri::test::mock_app();
        let server = MusicServer::new(Arc::new(state), app.handle().clone());
        Self {
            root,
            server,
            finished,
            failed,
        }
    }

    async fn call(&self, name: &str, args: Value) -> Result<Value, String> {
        super::call(&self.server, name, args).await
    }

    /// Every tool that could generate with Flash, choose it or download its weights.
    fn requests(&self) -> [(&'static str, Value); 6] {
        let selection = json!(gates::profile().selection);
        [
            (
                "generate_music",
                json!({"model_selection": selection, "prompt": "Warm jazz",
                    "instrumental": true, "duration": 30}),
            ),
            ("generate_music", json!({"source_song_id": self.failed})),
            ("retry_song", json!({"id": self.failed})),
            ("rerender_song", json!({"id": self.finished, "steps": 32})),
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
    assert_eq!(songs["total"], 2);
    assert_eq!(songs["songs"][0]["status"], "error");
    assert!(songs["songs"][1]["renditions"].is_null());
    let operations = flash.call("get_operations", json!({})).await.unwrap();
    assert_eq!(operations["operations"], json!([]));
    assert!(consent::ensure(crate::flash::PROVIDER, flash.root.path()).is_err());
}

#[tokio::test]
async fn with_consent_songs_are_queued_with_their_options() {
    let flash = Flash::new();
    consent::accept_for_test(flash.root.path());
    for (name, args) in &flash.requests()[..5] {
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
            "UPDATE main.songs SET params=json_set(params,'$.flash',json(?1)) WHERE id=?2",
            [&continued.to_string(), &flash.failed],
        )
        .unwrap();
    let variant = json!({"source_song_id": flash.failed});
    let queued = flash.call("generate_music", variant).await.unwrap();
    assert_eq!(flash.song(&queued).params["flash"], json!({"bpm": 90.0}));
}

#[tokio::test]
async fn another_quality_is_queued_for_complete_songs_only() {
    let flash = Flash::new();
    consent::accept_for_test(flash.root.path());
    let rerender = |id: &str, steps: u32| {
        let args = json!({"id": id, "steps": steps});
        flash.call("rerender_song", args)
    };
    let refused = rerender(&flash.failed, 32).await.unwrap_err();
    assert!(refused.contains("Only finished"), "{refused}");
    let refused = rerender(&flash.finished, 48).await.unwrap_err();
    assert!(refused.contains("steps of their sampler"), "{refused}");

    let queued = rerender(&flash.finished, 32).await.unwrap();
    assert_eq!(queued["id"], flash.finished);
    assert_eq!(queued["rendition"]["status"], "queued");
    let refused = rerender(&flash.finished, 32).await.unwrap_err();
    assert!(refused.contains("already exists"), "{refused}");
    let song = flash.call("get_song", json!({"id": flash.finished}));
    let song = song.await.unwrap();
    assert_eq!(song["status"], "done");
    assert_eq!(song["completed"], false);
    assert_eq!(song["renditions"][1]["id"], queued["rendition"]["id"]);

    for change in [
        "UPDATE main.songs SET params=json_set(params,'$.flash.retake',json('{\"song_id\":\"a\",\"seconds\":5}'))",
        "UPDATE main.songs SET params=json_remove(params,'$.flash.retake'),
             result_meta=json_set(result_meta,'$.flash.draft',json('true'))",
    ] {
        flash.server.state.db.lock().execute(change, []).unwrap();
        let refused = rerender(&flash.finished, 100).await.unwrap_err();
        assert!(refused.contains("Drafts"), "{refused}");
    }
}

#[tokio::test]
async fn clients_leave_the_engine_settings_to_the_desktop() {
    let flash = Flash::new();
    for change in [
        json!({"flash_dit_precision": "4-bit"}),
        json!({"flash_low_vram": true}),
    ] {
        assert!(flash.call("update_settings", change).await.is_err());
    }
    let settings = flash.server.state.db.settings().unwrap();
    assert_eq!(settings.flash_dit_precision, Default::default());
    assert!(!settings.flash_low_vram);
}
