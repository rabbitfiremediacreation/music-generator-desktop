//! Proposals for the separated tracks, own curves and tool lists from before an app update.
use super::{
    call, definitions,
    versions::{finish_master, finished, square_wave, studio, SONG},
    MusicServer,
};
use crate::{mastering::own_curves::store::Entry, stems::wave::WaveFormat};
use serde_json::{json, Value};
use std::{
    path::Path,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::Duration,
};
use tauri::{test::MockRuntime, Listener};

const SECONDS: u32 = 5;

/// A song of a few seconds whose separated tracks its master kept. The vocals are silent.
fn separated() -> (tempfile::TempDir, MusicServer<MockRuntime>) {
    let (root, server) = studio();
    let songs = server.state.db.settings().unwrap().songs_dir;
    write(&Path::new(&songs).join("song.wav"), 0.2);
    let master = finish_master(&server.state);
    let tracks = root.path().join("stems/masters").join(master);
    std::fs::create_dir_all(&tracks).unwrap();
    for (role, level) in [
        ("vocals", 0.0),
        ("drums", 0.3),
        ("bass", 0.2),
        ("other", 0.1),
    ] {
        write(&tracks.join(format!("{role}.wav")), level);
    }
    (root, server)
}

/// Short beats of a tone with 110 Hz.
fn write(path: &Path, level: f64) {
    const RATE: u32 = 44_100;
    let mut wav = Vec::new();
    let frames = RATE * SECONDS;
    crate::stems::wave::header(&mut wav, WaveFormat::Float32, frames.into(), RATE, 2).unwrap();
    for frame in 0..frames {
        let time = f64::from(frame) / f64::from(RATE);
        let beat = (time * 2.0).fract() / 2.0;
        let tone = (std::f64::consts::TAU * 110.0 * time).sin();
        let sample = (level * (-beat * 12.0).exp() * tone) as f32;
        wav.extend([sample; 2].into_iter().flat_map(f32::to_le_bytes));
    }
    std::fs::write(path, wav).unwrap();
}

async fn propose(server: &MusicServer<MockRuntime>, args: Value) -> Value {
    let accepted = call(server, "propose_master", args).await.unwrap();
    let operation = finished(server, accepted).await;
    assert_eq!(operation["status"], "completed", "{operation}");
    operation["result"].clone()
}

#[tokio::test]
async fn a_proposal_goes_back_into_a_master_unchanged_or_adjusted() {
    let (_root, server) = separated();
    let state = server.state.clone();
    let sql = "UPDATE main.songs SET caption='deep house'";
    state.db.lock().execute(sql, []).unwrap();
    let proposal = propose(&server, json!({"id": SONG, "preset": "punchy"})).await;
    assert_eq!(proposal["style"], "electronic");
    let mut treatment = proposal["treatment"].clone();
    for role in ["drums", "bass", "other"] {
        assert!(treatment[role]["compressor"]["ratio"].is_number(), "{role}");
    }
    assert!(treatment.get("vocals").is_none(), "silent: {treatment}");
    assert!(
        state.db.claim_work().unwrap().is_none(),
        "nothing is queued"
    );

    let adjusted = {
        let mut treatment = treatment.clone();
        treatment["bass"]["equalizer"]["low"]["gain"] = json!(-2.5);
        treatment
    };
    for treatment in [treatment.take(), adjusted.clone()] {
        let args = json!({"id": SONG, "tracks": false, "preset": "punchy", "treatment": treatment});
        let queued = call(&server, "master_song", args).await.unwrap();
        assert_eq!(queued["master"]["options"]["treatment"], treatment);
        let job = json!({"target": "master", "id": queued["master"]["id"]});
        call(&server, "cancel_job", job).await.unwrap();
    }

    let args = json!({"id": SONG, "tracks": true, "preset": "punchy", "treatment": adjusted});
    let result = mastered(&server, args).await;
    assert_eq!(result["way"], "tracks");
    assert_eq!(result["treatment"], adjusted);
}

/// The result of a master with the arguments of `master_song`.
async fn mastered(server: &MusicServer<MockRuntime>, args: Value) -> Value {
    let state = &server.state;
    call(server, "master_song", args).await.unwrap();
    let app = server.app.clone();
    let worker = tokio::spawn(crate::jobs::worker(state.clone(), app));
    let waiting = json!({"id": SONG, "wait_seconds": 30});
    let song = tokio::time::timeout(Duration::from_secs(300), async {
        loop {
            let song = call(server, "get_song", waiting.clone()).await.unwrap();
            if song["completed"] == true {
                break song;
            }
        }
    })
    .await
    .expect("the master ends");
    state.begin_shutdown();
    worker.await.unwrap();
    assert_eq!(song["master"]["status"], "done", "{song}");
    song["master"]["result"].clone()
}

#[tokio::test]
async fn without_tracks_a_proposal_names_the_style_and_a_fade_for_a_song_that_breaks_off() {
    let (_root, server) = studio();
    let songs = server.state.db.settings().unwrap().songs_dir;
    std::fs::write(Path::new(&songs).join("song.wav"), square_wave()).unwrap();
    for (style, expected) in [(Value::Null, "neutral"), (json!("rock"), "rock")] {
        let proposal = propose(&server, json!({"id": SONG, "style": style})).await;
        assert_eq!(
            proposal,
            json!({"style": expected, "treatment": null, "fade_out": 0.5})
        );
    }
    let refused = call(&server, "master_song", json!({"id": SONG, "tracks": true})).await;
    let missing = refused.unwrap_err();
    assert!(missing.contains("engine is not installed"), "{missing}");
}

#[tokio::test]
async fn bands_of_the_dynamic_equalizer_reach_the_master_and_wrong_ones_are_refused() {
    let (_root, server) = studio();
    let master = |band: Value| {
        let args = json!({"id": SONG, "tracks": false, "dynamic_eq": {"song": [band]}});
        call(&server, "master_song", args)
    };
    let band = json!({"frequency": 3000.0, "q": 1.0, "threshold": -6.0, "reduction": 3.0});
    for (name, value) in [("frequency", 60.0), ("q", 9.0), ("reduction", 7.0)] {
        let mut wrong = band.clone();
        wrong[name] = json!(value);
        assert!(master(wrong).await.is_err(), "{name}");
    }
    let queued = master(band.clone()).await.unwrap();
    let options = &queued["master"]["options"];
    assert_eq!(options["dynamic_eq"]["song"], json!([band]));
}

#[tokio::test]
async fn the_strength_of_the_exciter_reaches_the_master_and_a_wrong_one_is_refused() {
    let (_root, server) = studio();
    let master = |strength: u8| {
        let args = json!({"id": SONG, "tracks": false, "exciter": strength});
        call(&server, "master_song", args)
    };
    assert!(master(101).await.is_err());
    let queued = master(50).await.unwrap();
    assert_eq!(queued["master"]["options"]["exciter"], 50);
}

#[tokio::test]
async fn a_fade_out_reaches_the_master_and_a_wrong_one_is_refused() {
    let (_root, server) = studio();
    let master = |seconds: Value| {
        let args = json!({"id": SONG, "tracks": false, "fade_out": seconds});
        call(&server, "master_song", args)
    };
    assert!(master(json!(16)).await.is_err());
    let queued = master(json!(4.5)).await.unwrap();
    assert_eq!(queued["master"]["options"]["fade_out"], json!(4.5));
}

#[tokio::test]
async fn shaped_hits_of_the_song_reach_the_master_and_wrong_ones_are_refused() {
    let (_root, server) = studio();
    let master = |transients: Value| {
        let args = json!({"id": SONG, "tracks": false, "transients": transients});
        call(&server, "master_song", args)
    };
    assert!(master(json!({"attack": 5})).await.is_err());
    let queued = master(json!({"attack": 4, "sustain": -3})).await.unwrap();
    let options = &queued["master"]["options"];
    assert_eq!(
        options["transients"],
        json!({"attack": 4.0, "sustain": -3.0})
    );
}

#[tokio::test]
async fn a_proposal_can_be_cancelled_and_reports_what_went_wrong() {
    let (_root, server) = separated();
    let accepted = call(&server, "propose_master", json!({"id": SONG}))
        .await
        .unwrap();
    let job = json!({"target": "operation", "id": accepted["operation_id"]});
    call(&server, "cancel_job", job).await.unwrap();
    let ended = loop {
        let operation = finished(&server, accepted.clone()).await;
        if operation["status"] != "cancelling" {
            break operation;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert_eq!(ended["status"], "cancelled", "{ended}");

    let unknown = json!({"id": SONG, "curve": {"id": uuid::Uuid::nil()}});
    let accepted = call(&server, "propose_master", unknown).await.unwrap();
    let failed = finished(&server, accepted).await;
    assert_eq!(failed["status"], "failed");
    let error = failed["error"].as_str().unwrap();
    assert!(error.contains("list_master_curves"), "{error}");
    let refused = json!({"id": SONG, "style_amount": 101});
    assert!(call(&server, "propose_master", refused).await.is_err());
}

/// Store two curves and return the first.
fn curves(server: &MusicServer<MockRuntime>) -> Entry {
    let sql =
        "INSERT INTO master_curves(id,name,levels,created_at) VALUES(?1,?2,'[]','2026-01-01')";
    for name in ["Mine", "Taken"] {
        let id = uuid::Uuid::new_v4().to_string();
        let row = [id.as_str(), name];
        server.state.db.lock().execute(sql, row).unwrap();
    }
    server.state.db.master_curves().unwrap().remove(0)
}

#[tokio::test]
async fn an_own_curve_is_renamed_and_deleted_only_after_a_confirmation() {
    let (_root, server) = studio();
    let id = curves(&server).id;
    let changes = curve_changes(&server);
    let changed = || changes.load(Ordering::Relaxed);
    let rename = |name: &str| {
        let args = json!({"id": id, "name": name});
        call(&server, "rename_master_curve", args)
    };
    let renamed = rename(" Night ").await.unwrap();
    assert_eq!(renamed, json!({"id": id, "name": "Night", "width": false}));
    let taken = rename("Taken").await.unwrap_err();
    assert!(taken.contains("already has this name"), "{taken}");
    assert_eq!(changed(), 1);

    let delete = |args: Value| call(&server, "delete_master_curve", args);
    let question = delete(json!({"id": id})).await.unwrap_err();
    assert!(
        question.contains("\"Night\"") && question.contains("confirm=true"),
        "{question}"
    );
    assert_eq!(server.state.db.master_curves().unwrap().len(), 2);
    assert_eq!(changed(), 1);
    let confirmed = json!({"id": id, "confirm": true});
    delete(confirmed.clone()).await.unwrap();
    let left = server.state.db.master_curves().unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].name, "Taken");
    for gone in [rename("Back").await, delete(confirmed).await] {
        assert!(gone.unwrap_err().contains("no own curve with this id"));
    }
    assert_eq!(changed(), 2);
}

/// Counts how often an open dialog hears that the own curves changed.
fn curve_changes(server: &MusicServer<MockRuntime>) -> Arc<AtomicUsize> {
    let changes = Arc::new(AtomicUsize::new(0));
    let heard = changes.clone();
    server.app.listen("master-curves-changed", move |_| {
        heard.fetch_add(1, Ordering::Relaxed);
    });
    changes
}

#[tokio::test]
async fn an_open_dialog_hears_of_a_curve_once_it_is_stored() {
    let (_root, server) = separated();
    let changes = curve_changes(&server);
    let args = json!({"name": "Mine", "song_ids": [SONG]});
    for status in ["completed", "failed"] {
        let accepted = call(&server, "create_master_curve", args.clone());
        let accepted = accepted.await.unwrap();
        let operation = finished(&server, accepted).await;
        assert_eq!(operation["status"], status, "{operation}");
        assert_eq!(changes.load(Ordering::Relaxed), 1);
    }
}

#[tokio::test]
async fn agents_with_an_old_tool_list_learn_how_to_renew_it() {
    let (_root, server) = studio();
    let hint = "loaded before an app update";
    let queued = call(&server, "master_song", json!({"id": SONG, "tracks": false})).await;
    assert!(queued.unwrap()["note"].as_str().unwrap().contains(hint));
    let refused = call(&server, "get_song", json!({"song": SONG})).await;
    assert!(refused.unwrap_err().contains(hint));
    let unknown = server.invoke("wait_song", json!({})).await.unwrap_err();
    assert!(unknown.message.contains(hint), "{unknown}");
}

#[test]
fn clients_see_no_alternatives_at_the_top_level_of_a_schema() {
    for (name, definition) in definitions() {
        for keyword in ["oneOf", "anyOf", "allOf"] {
            assert!(
                !definition.tool.input_schema.contains_key(keyword),
                "{name}: {keyword}"
            );
        }
    }
    let choose = &definitions()["select_song_version"].validator;
    assert!(!choose.is_valid(&json!({"id": SONG})));
    assert!(!choose.is_valid(&json!({"id": SONG, "steps": 16, "master": true})));
}
