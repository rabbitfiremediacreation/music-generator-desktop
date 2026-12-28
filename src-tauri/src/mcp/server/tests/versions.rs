//! Quality levels and masters of a finished song: start, wait, cancel, choose and remove.
use super::{call, fixture, MusicServer};
use crate::{
    engine::progress::Progress,
    mastering::{store::Outcome, Options, Way},
    runtime::OperationKind,
    state::AppState,
    stems::{
        jobs::Work,
        wave::{header, WaveFormat},
    },
};
use serde_json::{json, Value};
use std::{path::Path, time::Duration};
use tauri::test::MockRuntime;

pub(super) const SONG: &str = "song";

/// A library with one finished Flash song of 16 steps.
pub(super) fn studio() -> (tempfile::TempDir, MusicServer<MockRuntime>) {
    let (root, server) = fixture();
    store(&server.state, "song.wav");
    server
        .state
        .db
        .lock()
        .execute(
            "INSERT INTO main.songs(id,group_id,created_at,status,title,caption,seed,params,file,result_meta)
             VALUES(?1,'group','2026-01-01','done','Harbour','piano',7,'{\"inference_steps\":16}','song.wav','{\"flash\":{}}')",
            [SONG],
        )
        .unwrap();
    server.state.runtime.set_configured(true);
    (root, server)
}

fn store(state: &AppState, file: &str) {
    let songs = state.db.settings().unwrap().songs_dir;
    std::fs::create_dir_all(&songs).unwrap();
    std::fs::write(Path::new(&songs).join(file), file).unwrap();
}

/// Take the next job from the queue like the worker does.
fn claim(state: &AppState) -> String {
    match state.db.claim_work().unwrap() {
        Some(Work::Rendition(id) | Work::Master(id)) => id,
        _ => panic!("no version was queued"),
    }
}

fn finish_claimed_master(state: &AppState, id: &str) {
    state.db.render_master(id).unwrap();
    let file = format!("{id}.master.wav");
    store(state, &file);
    let outcome = Outcome {
        options: Options::default(),
        way: Way::Stereo,
        loudness_before: Some(-18.0),
        loudness_after: Some(-14.0),
        true_peak: None,
        limiting: None,
        audible: false,
        deepest: None,
        reach: None,
        treatment: None,
        effect: None,
        fallback: None,
    };
    state.db.finish_master(id, &file, &outcome).unwrap();
}

/// Master the active quality and return the ID of its master.
pub(super) fn finish_master(state: &AppState) -> String {
    state.db.enqueue_master(SONG, Options::default()).unwrap();
    let id = claim(state);
    finish_claimed_master(state, &id);
    id
}

fn queue_rendition(state: &AppState, steps: u32) {
    let song = state.db.song(SONG).unwrap();
    state.db.enqueue_rendition(&song, steps).unwrap();
}

fn finish_rendition(state: &AppState, steps: u32) {
    queue_rendition(state, steps);
    let id = claim(state);
    let file = format!("{id}.wav");
    store(state, &file);
    let meta = json!({"flash": {}});
    assert!(state.db.finish_rendition(&id, &file, &meta).unwrap());
}

async fn read(server: &MusicServer<MockRuntime>, wait_seconds: u32) -> Value {
    let args = json!({"id": SONG, "wait_seconds": wait_seconds});
    call(server, "get_song", args).await.unwrap()
}

#[tokio::test]
async fn a_master_is_made_heard_compared_and_removed() {
    let (root, server) = studio();
    let state = server.state.clone();
    let before = read(&server, 0).await;
    assert_eq!(before["completed"], true);
    assert_eq!(
        before["active_version"],
        json!({"steps": 16, "master": false})
    );

    let options = json!({"id": SONG, "tracks": false, "preset": "warm", "spectral": "strong",
        "maximizer": "clip", "loudness": "streaming", "tiktok": "mono_highs", "mix": {"bass": 1.5}});
    let started = call(&server, "master_song", options.clone()).await.unwrap();
    assert_eq!(started["master"]["status"], "queued");
    assert_eq!(
        started["master"]["options"],
        json!({"preset": "warm", "style_amount": 50, "low_end": 50, "spectral": "strong", "maximizer": "clip", "loudness": "streaming", "tiktok": "mono_highs",
            "tracks": false, "mix": {"vocals": 0.0, "drums": 0.0, "bass": 1.5, "other": 0.0}})
    );
    let refused = call(&server, "master_song", options).await.unwrap_err();
    assert!(refused.contains("being mastered"), "{refused}");
    let id = claim(&state);
    let removal = json!({"id": SONG, "master_id": id});
    let confirmed = json!({"id": SONG, "master_id": id, "confirm": true});
    let refused = call(&server, "remove_master", confirmed.clone()).await;
    assert!(refused.unwrap_err().contains("being mastered"));
    assert_eq!(started["master"]["id"], id);
    finish_claimed_master(&state, &id);
    let mastered = read(&server, 0).await;
    assert_eq!(mastered["completed"], true);
    assert_eq!(mastered["active_version"]["master"], true);
    assert_eq!(mastered["master"]["result"]["loudness_after"], -14.0);
    assert_eq!(mastered["path"], before["path"]);
    assert!(!mastered.to_string().contains("master.wav"));

    for master in [false, true] {
        let choice = json!({"id": SONG, "master": master});
        let chosen = call(&server, "select_song_version", choice).await.unwrap();
        assert_eq!(chosen["active_version"]["master"], master);
    }
    let refused = call(&server, "remove_master", removal).await;
    assert!(refused.unwrap_err().contains("confirm=true"));
    assert!(state.db.song(SONG).unwrap().master.is_some());
    call(&server, "remove_master", confirmed.clone())
        .await
        .unwrap();
    let removed = read(&server, 0).await;
    assert!(removed["master"].is_null());
    assert_eq!(removed["active_version"]["master"], false);
    let songs = root.path().join("songs");
    assert!(songs.join("song.wav").exists() && !songs.join(format!("{id}.master.wav")).exists());
    for (tool, args) in [
        ("remove_master", confirmed),
        ("select_song_version", json!({"id": SONG, "master": true})),
    ] {
        let refused = call(&server, tool, args).await.unwrap_err();
        assert!(refused.contains("has no master"), "{refused}");
    }
}

#[tokio::test(start_paused = true)]
async fn waiting_lasts_until_the_other_version_is_finished() {
    let (_root, server) = studio();
    let state = server.state.clone();
    queue_rendition(&state, 32);
    let waited = read(&server, 5).await;
    assert_eq!(waited["status"], "done");
    assert_eq!(
        (&waited["completed"], &waited["timed_out"]),
        (&json!(false), &json!(true))
    );

    let id = claim(&state);
    let operation = state.runtime.try_begin(OperationKind::Generation).unwrap();
    operation.start_song(&id);
    operation.report(Progress::new("synthesis"), 40);
    let running = read(&server, 0).await;
    assert_eq!(running["progress"]["job_id"], id);
    assert_eq!(running["progress"]["overall_percent"], 40);
    let (finished, ()) = tokio::join!(read(&server, 30), async {
        tokio::time::sleep(Duration::from_secs(3)).await;
        store(&state, "better.wav");
        let meta = json!({"flash": {}});
        state.db.finish_rendition(&id, "better.wav", &meta).unwrap();
    });
    assert_eq!(finished["completed"], true);
    assert_eq!(finished["active_version"]["steps"], 32);
}

#[tokio::test]
async fn cancelling_a_version_stops_exactly_this_job_and_keeps_the_song() {
    let (_root, server) = studio();
    let state = server.state.clone();
    queue_rendition(&state, 32);
    let id = claim(&state);
    let operation = state.runtime.try_begin(OperationKind::Generation).unwrap();
    operation.start_song(&id);
    let cancel = |target: &str, id: &str| {
        let args = json!({"target": target, "id": id});
        call(&server, "cancel_job", args)
    };
    for (target, other) in [("rendition", SONG), ("master", id.as_str()), ("song", SONG)] {
        let untouched = cancel(target, other).await.unwrap();
        assert_eq!(untouched["cancelled"], false, "{target}");
    }
    assert!(!operation.cancellation().is_cancelled());
    let cancelled = cancel("rendition", &id).await.unwrap();
    assert_eq!(cancelled["cancelled"], true);
    assert!(operation.cancellation().is_cancelled());

    state.db.enqueue_master(SONG, Options::default()).unwrap();
    let master = read(&server, 0).await["master"]["id"].clone();
    let cancelled = cancel("master", master.as_str().unwrap()).await.unwrap();
    assert_eq!(cancelled["cancelled"], true);
    let song = read(&server, 0).await;
    assert_eq!(
        (&song["status"], &song["completed"]),
        (&json!("done"), &json!(true))
    );
    assert_eq!(song["renditions"][1]["status"], "cancelled");
    assert_eq!(song["master"]["status"], "cancelled");
}

#[tokio::test]
async fn every_quality_keeps_its_own_master() {
    let (_root, server) = studio();
    let state = server.state.clone();
    finish_master(&state);
    finish_rendition(&state, 32);
    let better = read(&server, 0).await;
    assert_eq!(
        better["active_version"],
        json!({"steps": 32, "master": false})
    );
    assert!(better["master"].is_null());
    let choice = |steps: u32| {
        let args = json!({"id": SONG, "steps": steps});
        call(&server, "select_song_version", args)
    };
    assert_eq!(
        choice(16).await.unwrap()["active_version"],
        json!({"steps": 16, "master": true})
    );
    let refused = choice(24).await.unwrap_err();
    assert!(refused.contains("no finished rendition"), "{refused}");
}

#[tokio::test]
async fn unsuitable_songs_and_missing_models_are_refused_without_a_job() {
    let (_root, server) = studio();
    let state = server.state.clone();
    let master = |tracks: bool| {
        let args = json!({"id": SONG, "tracks": tracks});
        call(&server, "master_song", args)
    };
    let refused = master(true).await.unwrap_err();
    assert!(refused.contains("set_stem_model"), "{refused}");
    let operations = call(&server, "get_operations", json!({})).await.unwrap();
    assert_eq!(operations["operations"], json!([]));

    let settings = state.runtime.try_begin(OperationKind::Settings).unwrap();
    assert!(master(false).await.is_err());
    drop(settings);
    for change in [
        "UPDATE main.songs SET output_kind='midi'",
        "UPDATE main.songs SET output_kind='audio',status='error'",
    ] {
        state.db.lock().execute(change, []).unwrap();
        let refused = master(false).await.unwrap_err();
        assert_eq!(refused, "Song audio is unavailable");
    }
    let missing = json!({"id": "missing", "tracks": false});
    let refused = call(&server, "master_song", missing).await.unwrap_err();
    assert_eq!(refused, "Song not found");
    let loud = json!({"compressor": {"threshold": 0.0, "ratio": 2.0, "attack_ms": 10.0, "release_ms": 100.0},
        "equalizer": {"low": {"frequency": 100.0, "gain": 9.0}, "mid": {"frequency": 1000.0, "gain": 0.0},
            "high": {"frequency": 5000.0, "gain": 0.0}}});
    state
        .db
        .lock()
        .execute("UPDATE main.songs SET status='done'", [])
        .unwrap();
    let treated = |treatment: Value| {
        let args = json!({"id": SONG, "tracks": false, "treatment": treatment});
        call(&server, "master_song", args)
    };
    let refused = treated(json!({"vocals": loud})).await.unwrap_err();
    assert!(
        refused.contains("/treatment/vocals/equalizer/low/gain"),
        "{refused}"
    );
    let mut shaped = loud;
    shaped["equalizer"]["low"]["gain"] = json!(0.0);
    shaped["transients"] = json!({"attack": 2.0});
    let refused = treated(json!({"vocals": shaped})).await.unwrap_err();
    assert_eq!(refused, "stem_parameters");
    assert!(state.db.claim_work().unwrap().is_none());
    treated(json!({"drums": shaped})).await.unwrap();
}

#[tokio::test]
async fn a_confirmed_removal_hits_the_chosen_master_after_the_quality_changed() {
    let (_root, server) = studio();
    let state = server.state.clone();
    let first = finish_master(&state);
    let removal = json!({"id": SONG, "master_id": first});
    let question = call(&server, "remove_master", removal).await.unwrap_err();
    assert!(question.contains("16 steps"), "{question}");

    finish_rendition(&state, 32);
    let second = finish_master(&state);
    let confirmed = json!({"id": SONG, "master_id": first, "confirm": true});
    call(&server, "remove_master", confirmed.clone())
        .await
        .unwrap();
    let song = read(&server, 0).await;
    assert_eq!(song["masters"].as_array().unwrap().len(), 1);
    assert_eq!(song["masters"][0]["id"], second);
    assert_eq!(song["active_version"], json!({"steps": 32, "master": true}));
    let refused = call(&server, "remove_master", confirmed).await.unwrap_err();
    assert!(refused.contains("nothing was deleted"), "{refused}");
}

#[tokio::test]
async fn a_running_master_stays_visible_when_another_quality_becomes_active() {
    let (_root, server) = studio();
    let state = server.state.clone();
    queue_rendition(&state, 32);
    let rendition = claim(&state);
    state.db.enqueue_master(SONG, Options::default()).unwrap();
    store(&state, "better.wav");
    let meta = json!({"flash": {}});
    state
        .db
        .finish_rendition(&rendition, "better.wav", &meta)
        .unwrap();

    let master = claim(&state);
    let operation = state.runtime.try_begin(OperationKind::Generation).unwrap();
    operation.start_song(&master);
    operation.report(Progress::new("mastering"), 70);
    let running = read(&server, 0).await;
    assert_eq!(running["active_version"]["steps"], 32);
    assert!(running["master"].is_null());
    assert_eq!(running["completed"], false);
    assert_eq!(running["progress"]["job_id"], master);

    finish_claimed_master(&state, &master);
    let finished = read(&server, 0).await;
    assert_eq!(finished["completed"], true);
    let outcome = &finished["masters"][0];
    assert_eq!(
        (&outcome["id"], &outcome["steps"], &outcome["status"]),
        (&json!(master), &json!(16), &json!("done"))
    );
    assert_eq!(
        finished["active_version"],
        json!({"steps": 32, "master": false})
    );
}

#[tokio::test]
async fn an_agent_computes_a_curve_from_library_songs_and_masters_with_it() {
    let (_root, server) = studio();
    let state = server.state.clone();
    let songs = state.db.settings().unwrap().songs_dir;
    std::fs::write(Path::new(&songs).join("song.wav"), square_wave()).unwrap();
    let create = |args: Value| call(&server, "create_master_curve", args);
    for invalid in [
        json!({"name": "Mine", "song_ids": []}),
        json!({"name": "Mine", "song_ids": [SONG, SONG]}),
        json!({"name": "Mine", "song_ids": [SONG], "files": ["/reference.wav"]}),
        json!({"song_ids": [SONG]}),
    ] {
        assert!(create(invalid.clone()).await.is_err(), "{invalid}");
    }
    let path = json!({"name": "Mine", "song_ids": [format!("{songs}/song.wav")]});
    let refused = finished(&server, create(path).await.unwrap()).await;
    assert_eq!(refused["status"], "failed");
    assert_eq!(refused["error"], "Song not found");

    let started = create(json!({"name": "Mine", "song_ids": [SONG]}))
        .await
        .unwrap();
    let done = finished(&server, started).await;
    assert_eq!(done["status"], "completed", "{done}");
    let listed = call(&server, "list_master_curves", json!({}))
        .await
        .unwrap();
    assert_eq!(listed["curves"], json!([done["result"]]));
    let id = &done["result"]["id"];

    let master = |curve: Value, style: Value| {
        let args = json!({"id": SONG, "tracks": false, "curve": curve, "style": style});
        call(&server, "master_song", args)
    };
    let both = master(json!({"id": id}), json!("pop")).await.unwrap_err();
    assert!(both.contains("either style or curve"), "{both}");
    let unknown = json!({"id": uuid::Uuid::nil()});
    let unknown = master(unknown, Value::Null).await.unwrap_err();
    assert!(unknown.contains("list_master_curves"), "{unknown}");
    let values = json!({"id": id, "levels": [0.0]});
    assert!(master(values, Value::Null).await.is_err());
    let towards = |amounts: Value| {
        let mut args = json!({"id": SONG, "tracks": false, "curve": {"id": id}});
        args.as_object_mut()
            .unwrap()
            .extend(amounts.as_object().unwrap().clone());
        call(&server, "master_song", args)
    };
    for amount in ["style_amount", "low_end"] {
        let refused = towards(json!({amount: 101})).await.unwrap_err();
        assert!(refused.contains(amount), "{refused}");
    }
    for (amounts, style_amount, low_end) in [
        (json!({}), 50, 50),
        (json!({"style_amount": 80, "low_end": 30}), 80, 30),
        (json!({"low_end": 0}), 50, 0),
    ] {
        let queued = towards(amounts).await.unwrap();
        let options = &queued["master"]["options"];
        assert_eq!(options["curve"]["id"], *id);
        assert_eq!(options["style_amount"], style_amount);
        assert_eq!(options["low_end"], low_end);
        assert_eq!(options["tiktok"], "off");
        let job = json!({"target": "master", "id": queued["master"]["id"]});
        call(&server, "cancel_job", job).await.unwrap();
    }
}

/// Two seconds of a square wave at 500 Hz with 16 bit.
pub(super) fn square_wave() -> Vec<u8> {
    let mut wav = Vec::new();
    header(&mut wav, WaveFormat::Pcm16, 96_000, 48_000, 1).unwrap();
    wav.extend((0..96_000).flat_map(|frame| {
        let level: i16 = if frame / 48 % 2 == 0 { 3_000 } else { -3_000 };
        level.to_le_bytes()
    }));
    wav
}

/// The operation that `accepted` names, once it has ended.
pub(super) async fn finished(server: &MusicServer<MockRuntime>, accepted: Value) -> Value {
    loop {
        let args = json!({"operation_id": accepted["operation_id"]});
        let found = call(server, "get_operations", args).await.unwrap();
        let operation = &found["operations"][0];
        if operation["status"] != "running" {
            return operation.clone();
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}
