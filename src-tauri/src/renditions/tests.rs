use super::*;
use crate::stems::jobs::Work;
use serde_json::json;

const SONG: &str = "song";

fn flash_meta(score: &str, duration: f64) -> Value {
    json!({"duration": duration, "runtime": "flash-mlx",
        "flash": {"session_id": "s", "plan": {"bpm": 90}, "score": score, "music": "m", "draft": false}})
}

/// A library with one finished song of 16 steps and its file.
fn library() -> (tempfile::TempDir, Database) {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let folder = root.path().join("songs");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("song.wav"), b"standard").unwrap();
    let mut meta = flash_meta("X:1", 60.0);
    meta["cover_art"] = json!({"model": "old"});
    db.lock()
        .execute(
            "INSERT INTO main.songs(id,group_id,created_at,status,title,caption,seed,params,file,result_meta,engine)
             VALUES(?1,'group','2026-01-01','done','Harbour','piano',7,?2,'song.wav',?3,'ace-music-flash')",
            params![
                SONG,
                json!({"inference_steps": 16, "seed": 7}).to_string(),
                meta.to_string()
            ],
        )
        .unwrap();
    (root, db)
}

/// Queue, claim and finish a rendition like the worker does.
fn render(root: &tempfile::TempDir, db: &Database, steps: u32) -> String {
    db.enqueue_rendition(&db.song(SONG).unwrap(), steps)
        .unwrap();
    let Some(Work::Rendition(id)) = db.claim_work().unwrap() else {
        panic!("the rendition was not queued");
    };
    let file = format!("{id}.wav");
    std::fs::write(root.path().join("songs").join(&file), b"better").unwrap();
    assert!(db
        .finish_rendition(&id, &file, &flash_meta("X:1", 60.0))
        .unwrap());
    id
}

fn steps(db: &Database) -> Value {
    db.song(SONG).unwrap().params["inference_steps"].clone()
}

#[test]
fn a_song_uses_its_best_rendition_until_another_is_chosen() {
    let (root, db) = library();
    let best = render(&root, &db, 100);
    let song = db.song(SONG).unwrap();
    assert_eq!(song.file, Some(format!("{best}.wav")));
    assert_eq!(steps(&db), 100);
    render(&root, &db, 24);
    assert_eq!(steps(&db), 100);

    // A cover made in the meantime stays with the song.
    db.lock()
        .execute(
            "UPDATE main.songs SET result_meta=json_set(result_meta,'$.cover_art',json('{\"model\":\"new\"}'))",
            [],
        )
        .unwrap();
    db.select_rendition(SONG, 16).unwrap();
    let song = db.song(SONG).unwrap();
    assert_eq!(db.read_song_audio(SONG, false).unwrap(), b"standard");
    assert_eq!(song.result_meta.unwrap()["cover_art"]["model"], "new");
    let listed: Vec<_> = song.renditions.iter().map(|item| item.steps).collect();
    assert_eq!(listed, [16, 24, 100]);
    assert_eq!(db.songs(&Default::default()).unwrap().len(), 1);
}

#[test]
fn a_rendition_is_queued_once_and_can_be_repeated_after_a_failure() {
    let (_root, db) = library();
    let song = db.song(SONG).unwrap();
    let refusal = |steps| db.enqueue_rendition(&song, steps).unwrap_err().to_string();
    assert_eq!(refusal(16), "flash_quality_exists");
    assert_eq!(refusal(17), "flash_quality_unavailable");
    db.enqueue_rendition(&song, 32).unwrap();
    assert_eq!(refusal(32), "flash_quality_exists");
    assert!(db.busy().unwrap());
    assert_eq!(db.pending_song_params().unwrap().len(), 1);
    let active = db.active_work().unwrap();
    assert_eq!(
        (&active[0]["kind"], &active[0]["title"]),
        (&json!("quality"), &json!("Harbour"))
    );
    assert!(db.trash_song(SONG).is_err());

    let Some(Work::Rendition(id)) = db.claim_work().unwrap() else {
        panic!("the rendition was not queued");
    };
    db.fail_rendition(&id, &message("flash_out_of_memory"))
        .unwrap();
    let failed = &db.song(SONG).unwrap().renditions[1];
    assert_eq!(failed.error.as_deref(), Some("flash_out_of_memory"));
    assert_eq!(steps(&db), 16);
    db.enqueue_rendition(&song, 32).unwrap();
    assert!(db.cancel_rendition(&id).unwrap());
    assert!(db.claim_work().unwrap().is_none());
    assert_eq!(
        db.select_rendition(SONG, 32).unwrap_err().to_string(),
        "flash_quality_missing"
    );
}

#[test]
fn the_levels_take_the_steps_of_the_method_the_song_was_rendered_with() {
    let (_root, db) = library();
    let mut song = db.song(SONG).unwrap();
    for (sampler, levels) in [
        (Value::Null, [16, 24, 32, 100]),
        (json!("midpoint"), [16, 24, 32, 100]),
        (json!("euler"), [32, 48, 64, 100]),
        (json!("ab3"), [31, 47, 63, 100]),
    ] {
        song.params["flash"] = json!({ "sampler": sampler });
        let offered = |steps: &u32| is_level(&song, *steps);
        assert_eq!((1..=100).filter(offered).collect::<Vec<_>>(), levels);
    }
    let refusal = db.enqueue_rendition(&song, 24).unwrap_err();
    assert_eq!(refusal.to_string(), "flash_quality_unavailable");
    db.enqueue_rendition(&song, 63).unwrap();
    db.lock()
        .execute(
            "UPDATE main.songs SET params=json_set(params,'$.flash.sampler','ab3')",
            [],
        )
        .unwrap();
    let listed = db.song(SONG).unwrap().renditions;
    assert!(listed.iter().all(|item| item.sampler == Some(Sampler::Ab3)));
}

#[test]
fn an_interrupted_rendition_returns_to_the_queue() {
    let (root, db) = library();
    db.enqueue_rendition(&db.song(SONG).unwrap(), 24).unwrap();
    db.claim_work().unwrap().unwrap();
    drop(db);
    let db = Database::open(root.path()).unwrap();
    assert!(matches!(db.claim_work().unwrap(), Some(Work::Rendition(_))));
}

#[test]
fn files_of_all_renditions_belong_to_the_library_and_leave_with_the_song() {
    let (root, db) = library();
    let id = render(&root, &db, 32);
    let folder = root.path().join("songs");
    let mut expected = vec!["song.wav".to_owned(), format!("{id}.wav")];
    expected.sort();
    assert_eq!(db.result_files(&folder).unwrap(), expected);
    db.trash_song(SONG).unwrap();
    db.purge_songs(&[SONG.into()]).unwrap();
    assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 0);
    let left: u32 = db
        .lock()
        .query_row("SELECT COUNT(*) FROM song_renditions", [], |row| row.get(0))
        .unwrap();
    assert_eq!(left, 0);
}

#[test]
fn only_the_same_music_may_join_a_song() {
    let (_root, db) = library();
    let mut song = db.song(SONG).unwrap();
    ensure_repeatable(&song).unwrap();
    let original = 60.0;
    song.result_meta = Some(flash_meta("X:1", original));
    assert!(ensure_same_music(&song, "m", &flash_meta("X:1\n", original)).is_ok());
    assert!(ensure_same_music(&song, "other", &flash_meta("X:1", original)).is_err());
    for other in [
        flash_meta("X:2", original),
        flash_meta("X:1", original + 2.0),
    ] {
        assert!(ensure_same_music(&song, "m", &other).is_err());
    }
    let mut retake = song.clone();
    retake.params["flash"] = json!({"retake": {"song_id": "a", "seconds": 4}});
    let mut draft = song.clone();
    draft.result_meta.as_mut().unwrap()["flash"]["draft"] = json!(true);
    for song in [retake, draft] {
        assert!(ensure_repeatable(&song).is_err());
    }
}
