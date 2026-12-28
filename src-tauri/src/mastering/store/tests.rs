use super::*;
use crate::{mastering::Preset, stems::jobs::Work};
use serde_json::json;

const SONG: &str = "song";

/// A library with one finished song and its file.
fn library() -> (tempfile::TempDir, Database) {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let folder = root.path().join("songs");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("song.wav"), b"original").unwrap();
    db.lock()
        .execute(
            "INSERT INTO main.songs(id,group_id,created_at,status,title,caption,seed,params,file)
             VALUES(?1,'group','2026-01-01','done','Harbour','piano',7,'{}','song.wav')",
            [SONG],
        )
        .unwrap();
    (root, db)
}

/// Queue and claim a master like the worker does.
fn claim(db: &Database, options: Options) -> String {
    db.enqueue_master(SONG, options).unwrap();
    let Some(Work::Master(id)) = db.claim_work().unwrap() else {
        panic!("the master was not queued");
    };
    id
}

fn finish(root: &tempfile::TempDir, db: &Database, options: Options, file: &str) -> Option<String> {
    let id = claim(db, options);
    db.render_master(&id).unwrap();
    std::fs::write(root.path().join("songs").join(file), file).unwrap();
    let outcome = Outcome {
        options,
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
    db.finish_master(&id, file, &outcome).unwrap()
}

#[test]
fn a_finished_master_is_heard_while_everything_else_keeps_the_original() {
    let (root, db) = library();
    let options = Options {
        preset: Preset::Warm,
        ..Options::default()
    };
    assert_eq!(finish(&root, &db, options, "one.wav"), None);
    let song = db.song(SONG).unwrap();
    assert!(song.listening_path().unwrap().ends_with("one.wav"));
    assert!(song.audio_path().unwrap().ends_with("song.wav"));
    assert_eq!(db.read_song_audio(SONG, true).unwrap(), b"one.wav");
    assert_eq!(db.read_song_audio(SONG, false).unwrap(), b"original");
    let master = song.master.unwrap();
    assert_eq!(master.result.unwrap().options, options);
    assert!(master.finished_at.is_some());

    db.select_master(SONG, false).unwrap();
    let song = db.song(SONG).unwrap();
    assert_eq!(song.listening_path(), song.audio_path());
    let export = root.path().join("export.wav");
    db.export_audio(SONG, &export).unwrap();
    assert_eq!(std::fs::read(&export).unwrap(), b"original");
    db.select_master(SONG, true).unwrap();
    db.export_audio(SONG, &export).unwrap();
    assert_eq!(std::fs::read(&export).unwrap(), b"one.wav");
}

#[test]
fn a_song_names_the_effect_of_its_master_and_only_the_job_gets_the_settings() {
    let (_root, db) = library();
    let effect = json!({"bundle": "/a.vst3", "class_id": "AB", "name": "Tape", "vendor": "Maker", "state": "c3RhdGU="});
    let recipe = Recipe {
        options: Options::default(),
        effect: Some(serde_json::from_value(effect.clone()).unwrap()),
    };
    db.enqueue_master(SONG, recipe.clone()).unwrap();
    let master = json!(db.song(SONG).unwrap().master.unwrap());
    assert_eq!(master["effect"], "Tape");
    assert_eq!(master["options"], json!(Options::default()));
    assert!(!json!(db.masters(SONG).unwrap())
        .to_string()
        .contains("a.vst3"));
    assert_eq!(json!(db.master_effect(SONG).unwrap()), effect);
    let Some(Work::Master(id)) = db.claim_work().unwrap() else {
        panic!("the master was not queued");
    };
    assert_eq!(db.master_job(&id).unwrap().effect, recipe.effect);
    db.fail_master(&id, &message("effect_crashed")).unwrap();
    db.enqueue_master(SONG, Options::default()).unwrap();
    assert_eq!(db.master_effect(SONG).unwrap(), None);
}

#[test]
fn a_new_attempt_replaces_the_master_only_when_it_succeeds() {
    let (root, db) = library();
    finish(&root, &db, Options::default(), "one.wav");
    let first = db.song(SONG).unwrap().master.unwrap();
    let id = claim(&db, Options::default());
    assert_eq!(id, first.id);
    let running = db.enqueue_master(SONG, Options::default()).unwrap_err();
    assert_eq!(running.to_string(), "master_running");
    assert!(db.remove_master(SONG, &id).is_err());
    assert!(db.trash_song(SONG).is_err());
    db.fail_master(&id, &message("master_format")).unwrap();
    let song = db.song(SONG).unwrap();
    assert!(song.listening_path().unwrap().ends_with("one.wav"));
    let failed = song.master.unwrap();
    assert_eq!(failed.status, "error");
    assert_eq!(failed.finished_at, first.finished_at);
    let replaced = finish(&root, &db, Options::default(), "two.wav");
    assert_eq!(replaced.as_deref(), Some("one.wav"));
    assert!(db
        .song(SONG)
        .unwrap()
        .listening_path()
        .unwrap()
        .ends_with("two.wav"));
}

#[test]
fn a_cancelled_run_stores_nothing() {
    let (_root, db) = library();
    let id = claim(&db, Options::default());
    assert!(db.cancel_master(&id).unwrap());
    assert!(matches!(db.render_master(&id), Err(Error::Cancelled)));
    assert!(matches!(db.master_job(&id), Err(Error::Cancelled)));
    let outcome = Outcome {
        options: Options::default(),
        way: Way::Stereo,
        loudness_before: None,
        loudness_after: None,
        true_peak: None,
        limiting: None,
        audible: false,
        deepest: None,
        reach: None,
        treatment: None,
        effect: None,
        fallback: None,
    };
    assert!(db.finish_master(&id, "late.wav", &outcome).is_err());
    assert!(!db.cancel_master(&id).unwrap());
    assert_eq!(db.song(SONG).unwrap().master.unwrap().status, "cancelled");
}

#[test]
fn every_original_file_has_its_own_master() {
    let (root, db) = library();
    finish(&root, &db, Options::default(), "one.wav");
    let songs = root.path().join("songs");
    std::fs::write(songs.join("better.wav"), b"better").unwrap();
    activate(&db, "better.wav");
    let song = db.song(SONG).unwrap();
    assert!(song.master.is_none());
    assert!(song.listening_path().unwrap().ends_with("better.wav"));
    finish(&root, &db, Options::default(), "two.wav");
    activate(&db, "song.wav");
    assert!(db
        .song(SONG)
        .unwrap()
        .listening_path()
        .unwrap()
        .ends_with("one.wav"));
    assert_eq!(db.master_files(&songs).unwrap().len(), 2);
    db.trash_song(SONG).unwrap();
    db.purge_songs(&[SONG.into()]).unwrap();
    for file in ["song.wav", "one.wav", "two.wav"] {
        assert!(!songs.join(file).exists(), "{file}");
    }
}

#[test]
fn removing_a_master_leaves_only_the_original() {
    let (root, db) = library();
    finish(&root, &db, Options::default(), "one.wav");
    let id = db.song(SONG).unwrap().master.unwrap().id;
    let tracks = root.path().join("stems/masters").join(&id);
    std::fs::create_dir_all(&tracks).unwrap();
    crate::mastering::separation::discard_unused(&db).unwrap();
    assert!(tracks.is_dir());
    db.remove_master(SONG, &id).unwrap();
    crate::mastering::separation::discard_unused(&db).unwrap();
    assert!(!tracks.exists());
    assert!(!root.path().join("songs/one.wav").exists());
    assert_eq!(db.read_song_audio(SONG, false).unwrap(), b"original");
    assert!(db.song(SONG).unwrap().master.is_none());
}

#[test]
fn a_missing_master_file_falls_back_to_the_original() {
    let (root, db) = library();
    finish(&root, &db, Options::default(), "one.wav");
    std::fs::remove_file(root.path().join("songs/one.wav")).unwrap();
    let song = db.song(SONG).unwrap();
    assert_eq!(song.listening_path(), song.audio_path());
    assert!(song.master.unwrap().result.is_none());
}

#[test]
fn the_queue_shows_the_run_and_continues_it_after_a_restart() {
    let (root, db) = library();
    let options = Options {
        tracks: true,
        ..Options::default()
    };
    let id = claim(&db, options);
    assert_eq!(db.song(SONG).unwrap().master.unwrap().status, "separating");
    let work = db.active_work().unwrap();
    assert_eq!(
        (&work[0]["kind"], &work[0]["status"]),
        (&"master".into(), &"running".into())
    );
    drop(db);
    let db = Database::open(root.path()).unwrap();
    let Some(Work::Master(again)) = db.claim_work().unwrap() else {
        panic!("the master was lost");
    };
    assert_eq!(again, id);
}

#[test]
fn only_finished_recordings_with_a_small_mix_change_are_accepted() {
    let (_root, db) = library();
    let mut options = Options::default();
    options.mix.vocals = 3.5;
    assert!(db.enqueue_master(SONG, options).is_err());
    options.mix.vocals = f64::NAN;
    assert!(db.enqueue_master(SONG, options).is_err());
    db.lock()
        .execute("UPDATE main.songs SET status='error'", [])
        .unwrap();
    assert!(db.enqueue_master(SONG, Options::default()).is_err());
}

#[test]
fn a_restored_master_beyond_the_limits_is_refused() {
    let (_root, db) = library();
    let options = Options {
        tracks: true,
        ..Options::default()
    };
    let id = claim(&db, options);
    assert!(db.master_job(&id).is_ok());
    let mut stored = serde_json::to_value(options).unwrap();
    stored["treatment"]["vocals"] = serde_json::json!({
        "compressor": {"threshold": -6.0, "ratio": 8.0, "attack_ms": 10.0, "release_ms": 100.0},
        "equalizer": {
            "low": {"frequency": 100.0, "gain": 0.0},
            "mid": {"frequency": 1000.0, "gain": 0.0},
            "high": {"frequency": 5000.0, "gain": 0.0}
        }
    });
    db.lock()
        .execute(
            "UPDATE song_masters SET options=?1 WHERE id=?2",
            rusqlite::params![stored.to_string(), id],
        )
        .unwrap();
    assert!(db.master_job(&id).is_err());
}

/// Give the song a second quality level and play it from now on.
fn add_level(root: &tempfile::TempDir, db: &Database, file: &str) {
    std::fs::write(root.path().join("songs").join(file), file).unwrap();
    for (steps, file) in [(8, "song.wav"), (30, file)] {
        db.lock()
            .execute(
                "INSERT INTO song_renditions(id,song_id,steps,status,file,created_at)
                 VALUES(?1,?2,?3,'done',?1,'2026-01-01')",
                params![file, SONG, steps],
            )
            .unwrap();
    }
    activate(db, file);
}

fn activate(db: &Database, file: &str) {
    db.lock()
        .execute("UPDATE main.songs SET file=?1", [file])
        .unwrap();
}

#[tokio::test]
async fn an_export_never_replaces_a_file_of_the_library() {
    let (root, db) = library();
    finish(&root, &db, Options::default(), "one.wav");
    add_level(&root, &db, "better.wav");
    finish(&root, &db, Options::default(), "two.wav");
    let db = std::sync::Arc::new(db);
    let songs = root.path().join("songs");
    for master in [true, false] {
        db.select_master(SONG, master).unwrap();
        for file in ["song.wav", "one.wav", "better.wav", "two.wav"] {
            let before = std::fs::read(songs.join(file)).unwrap();
            assert!(db.export_audio(SONG, &songs.join(file)).is_err());
            for kind in ["audio", "zip", "lyrics"] {
                let exported = crate::exports::export(
                    db.clone(),
                    PathBuf::new(),
                    kind.into(),
                    Some(SONG.into()),
                    None,
                    songs.join(file),
                    tokio_util::sync::CancellationToken::new(),
                );
                assert!(exported.await.is_err(), "{kind} over {file}");
            }
            assert_eq!(std::fs::read(songs.join(file)).unwrap(), before);
        }
    }
}

#[test]
fn a_master_for_another_quality_level_respects_the_choice_for_the_current_one() {
    let (root, db) = library();
    add_level(&root, &db, "better.wav");
    finish(&root, &db, Options::default(), "two.wav");
    db.select_master(SONG, false).unwrap();
    activate(&db, "song.wav");
    let id = claim(&db, Options::default());
    db.render_master(&id).unwrap();
    activate(&db, "better.wav");
    let outcome = Outcome {
        options: Options::default(),
        way: Way::Stereo,
        loudness_before: None,
        loudness_after: None,
        true_peak: None,
        limiting: None,
        audible: false,
        deepest: None,
        reach: None,
        treatment: None,
        effect: None,
        fallback: None,
    };
    std::fs::write(root.path().join("songs/one.wav"), "one").unwrap();
    db.finish_master(&id, "one.wav", &outcome).unwrap();
    let song = db.song(SONG).unwrap();
    assert_eq!(song.listening_path(), song.audio_path());
    db.select_master(SONG, true).unwrap();
    activate(&db, "song.wav");
    let song = db.song(SONG).unwrap();
    assert!(song.listening_path().unwrap().ends_with("one.wav"));
}

#[test]
fn attempts_take_turns_with_the_file_name_and_leave_nothing_behind() {
    let (root, db) = library();
    let songs = root.path().join("songs");
    let mut used = Vec::new();
    for _ in 0..3 {
        let id = claim(&db, Options::default());
        let file = db.master_job(&id).unwrap().file;
        db.fail_master(&id, &message("master_format")).unwrap();
        finish(&root, &db, Options::default(), &file);
        used.push(file);
    }
    assert!(used[0] != used[1] && used[0] == used[2]);
    std::fs::write(songs.join(part(&used[1])), b"crashed").unwrap();
    std::fs::write(songs.join("foreign.master.wav"), b"foreign").unwrap();
    let id = db.song(SONG).unwrap().master.unwrap().id;
    db.remove_master(SONG, &id).unwrap();
    let mut left: Vec<_> = std::fs::read_dir(&songs)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    left.sort();
    assert_eq!(left, ["foreign.master.wav", "song.wav"]);
}

fn masters(db: &Database) -> usize {
    db.master_ids().unwrap().len()
}

#[test]
fn an_import_leaves_masters_without_a_file_behind() {
    for lost in [false, true] {
        let (root, db) = library();
        finish(&root, &db, Options::default(), "one.wav");
        let levels = serde_json::to_string(&[Some(0.0); crate::mastering::curve::BANDS]).unwrap();
        db.lock()
            .execute(
                "INSERT INTO master_curves VALUES('4d2b6e0a-0000-4000-8000-000000000000','Mine',?1,'2026-01-01',-6.5)",
                [levels],
            )
            .unwrap();
        if lost {
            std::fs::remove_file(root.path().join("songs/one.wav")).unwrap();
        }
        let target = tempfile::tempdir().unwrap();
        let songs = target.path().join("songs");
        let imported = Database::open(target.path()).unwrap();
        crate::import::import_library(
            &imported,
            &crate::import::ImportRequest {
                root: root.path().to_string_lossy().into(),
                songs_source: None,
                songs_dir: songs.to_string_lossy().into(),
                allow_partial: false,
            },
            &tokio_util::sync::CancellationToken::new(),
            |_| {},
        )
        .unwrap();
        assert_eq!(masters(&imported), usize::from(!lost));
        let curve = &imported.master_curves().unwrap()[0];
        assert_eq!((curve.name.as_str(), curve.width), ("Mine", true));
        std::fs::write(songs.join("one.wav"), b"foreign").unwrap();
        let heard = imported.song(SONG).unwrap();
        assert_eq!(heard.listening_path() == heard.audio_path(), lost);
        imported.trash_song(SONG).unwrap();
        imported.purge_songs(&[SONG.into()]).unwrap();
        assert_eq!(songs.join("one.wav").exists(), lost);
    }
}
