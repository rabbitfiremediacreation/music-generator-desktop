use super::*;
use crate::{mastering::Preset, stems::jobs::Work};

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
            "INSERT INTO songs(id,group_id,created_at,status,title,caption,seed,params,file)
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
fn a_new_attempt_replaces_the_master_only_when_it_succeeds() {
    let (root, db) = library();
    finish(&root, &db, Options::default(), "one.wav");
    let first = db.song(SONG).unwrap().master.unwrap();
    let id = claim(&db, Options::default());
    assert_eq!(id, first.id);
    let running = db.enqueue_master(SONG, Options::default()).unwrap_err();
    assert_eq!(running.to_string(), "master_running");
    assert!(db.remove_master(SONG, &id).is_err());
    assert!(db.delete_song(SONG).is_err());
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
    let activate = |file: &str| {
        db.lock()
            .execute("UPDATE songs SET file=?1", [file])
            .unwrap();
    };
    activate("better.wav");
    let song = db.song(SONG).unwrap();
    assert!(song.master.is_none());
    assert!(song.listening_path().unwrap().ends_with("better.wav"));
    finish(&root, &db, Options::default(), "two.wav");
    activate("song.wav");
    assert!(db
        .song(SONG)
        .unwrap()
        .listening_path()
        .unwrap()
        .ends_with("one.wav"));
    assert_eq!(db.master_files(&songs).unwrap().len(), 2);
    db.delete_song(SONG).unwrap();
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
        .execute("UPDATE songs SET status='error'", [])
        .unwrap();
    assert!(db.enqueue_master(SONG, Options::default()).is_err());
}
