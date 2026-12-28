use super::*;
use crate::{
    import::{import_library, preview, preview_move, ImportRequest},
    types::SongFilter,
};
use std::{collections::BTreeSet, fs, path::PathBuf};
use tokio_util::sync::CancellationToken;

/// Everything on disk that belongs to the song `full`.
const FILES: [&str; 4] = [
    "full.wav",
    "better.wav",
    "full.master.wav",
    "full.cover.png",
];

/// A folder with one plain song and one with a cover, two quality levels, a master and a stem project.
fn library() -> (tempfile::TempDir, Database) {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let songs = root.path().join("songs");
    fs::create_dir_all(&songs).unwrap();
    for file in FILES.iter().chain(&["plain.wav"]) {
        fs::write(songs.join(file), file).unwrap();
    }
    for folder in ["stems/masters/full", "stems/sources/a", "stems/projects/b"] {
        fs::create_dir_all(root.path().join(folder)).unwrap();
    }
    db.lock()
        .execute_batch(
            r#"INSERT INTO folders VALUES('folder','Night','2026-01-01');
            INSERT INTO main.songs(id,group_id,created_at,status,title,caption,seed,params,file,folder_id,favorite,result_meta)
            VALUES('full','group','2026-01-01','done','Harbour','piano',7,'{}','full.wav','folder',1,'{"cover_art":{}}'),
                ('plain','group','2026-01-02','done','Street','drums',7,'{}','plain.wav','folder',0,NULL);
            INSERT INTO song_renditions(id,song_id,steps,status,file,result_meta,created_at)
            VALUES('full','full',16,'done','full.wav','{}','2026-01-01'),
                ('better','full',32,'done','better.wav','{}','2026-01-01');
            INSERT INTO song_masters(id,song_id,source,options,status,file,created_at)
            VALUES('full','full','full.wav','{"tracks":false}','done','full.master.wav','2026-01-01');
            INSERT INTO stem_sources VALUES('a','full','{}');
            INSERT INTO stem_jobs(id,source_id,request,status,phase,created_at)
            VALUES('b','a','{"preview":false}','done','done','2026-01-01');"#,
        )
        .unwrap();
    (root, db)
}

fn visible(db: &Database) -> Vec<String> {
    let songs = db.songs(&SongFilter::default()).unwrap();
    songs.into_iter().map(|song| song.id).collect()
}

fn trashed(db: &Database) -> Vec<String> {
    db.trash()
        .unwrap()
        .into_iter()
        .map(|song| song.id)
        .collect()
}

fn files(folder: &Path) -> BTreeSet<String> {
    let entries = fs::read_dir(folder).unwrap();
    entries
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect()
}

fn rows(db: &Database, table: &str) -> u32 {
    let query = format!("SELECT COUNT(*) FROM {table}");
    db.lock().query_row(&query, [], |row| row.get(0)).unwrap()
}

#[test]
fn a_restored_song_has_everything_it_had_before() {
    let (root, db) = library();
    let snapshot = |db: &Database| {
        let mut song = db.song("full").unwrap();
        let master = song.master_path.take();
        (serde_json::to_value(song).unwrap(), master)
    };
    let before = snapshot(&db);
    let (song, master) = &before;
    assert_eq!(song["stem_project_count"], 1);
    assert_eq!(song["renditions"].as_array().unwrap().len(), 2);
    assert!(master.is_some() && song["cover_path"].is_string());

    db.trash_song("full").unwrap();
    assert_eq!(visible(&db), ["plain"]);
    let entry = &db.trash().unwrap()[0];
    assert_eq!((entry.id.as_str(), entry.has_cover), ("full", true));
    assert_eq!(files(&root.path().join("songs")).len(), 5);

    db.restore_song("full").unwrap();
    assert!(db.trash().unwrap().is_empty());
    assert_eq!(snapshot(&db), before);
}

#[test]
fn deleting_permanently_removes_all_files_of_that_song_but_not_its_stem_project() {
    let (root, db) = library();
    db.trash_song("full").unwrap();
    db.trash_song("plain").unwrap();
    assert_eq!(trashed(&db), ["plain", "full"]);

    db.purge_songs(&["full".into()]).unwrap();
    assert_eq!(trashed(&db), ["plain"]);
    assert_eq!(
        files(&root.path().join("songs")),
        BTreeSet::from(["plain.wav".into()])
    );
    assert_eq!(rows(&db, "song_renditions"), 0);
    assert_eq!(rows(&db, "song_masters"), 0);
    assert!(!root.path().join("stems/masters/full").exists());
    assert_eq!(rows(&db, "stem_jobs"), 1);
    assert!(root.path().join("stems/projects/b").exists());
    assert!(db.restore_song("full").is_err());
}

#[test]
fn emptying_the_trash_touches_only_the_named_songs_and_survives_a_failure() {
    let (root, db) = library();
    let error = db.purge_songs(&["full".into()]).unwrap_err();
    assert_eq!(error.to_string(), "Song not found");
    assert_eq!(files(&root.path().join("songs")).len(), 5);

    db.trash_song("full").unwrap();
    db.trash_song("plain").unwrap();
    let blocked = root.path().join("songs/full.wav");
    fs::remove_file(&blocked).unwrap();
    fs::create_dir(&blocked).unwrap();
    assert!(db.purge_songs(&["full".into(), "plain".into()]).is_err());
    assert_eq!(trashed(&db), ["full"]);
    fs::remove_dir(&blocked).unwrap();
    db.purge_songs(&["full".into()]).unwrap();
    assert!(trashed(&db).is_empty());
    assert!(files(&root.path().join("songs")).is_empty());
}

#[test]
fn a_song_in_the_trash_appears_nowhere_else() {
    let (_root, db) = library();
    db.trash_song("full").unwrap();
    assert_eq!(db.song("full").unwrap_err().to_string(), "Song not found");
    let search = SongFilter {
        q: "Harbour".into(),
        ..Default::default()
    };
    assert_eq!(db.song_page(&search, 0, 10).unwrap().total, 0);
    let folders = db.folders().unwrap();
    assert_eq!(folders["all"], 1);
    assert_eq!(folders["folders"][0]["count"], 1);
    assert_eq!(db.queue().unwrap()["library"]["count"], 1);
    assert_eq!(db.export_song_ids("").unwrap(), ["plain"]);
    assert!(db.read_song_audio("full", false).is_err());
    let finished = db.completed_work(0).unwrap().to_string();
    assert!(finished.contains("Street") && !finished.contains("Harbour"));
    assert_eq!(db.song("plain").unwrap().letter, "");
}

#[test]
fn a_song_in_the_trash_cannot_be_changed_or_started_again() {
    let (_root, db) = library();
    db.lock()
        .execute("UPDATE main.songs SET status='error' WHERE id='full'", [])
        .unwrap();
    db.trash_song("full").unwrap();
    assert!(db.trash_song("full").is_err());
    db.retry("full").unwrap();
    db.patch(
        "full",
        &serde_json::json!({"title": "Changed", "folder_id": null}),
    )
    .unwrap();
    assert!(!db.busy().unwrap());
    db.restore_song("full").unwrap();
    let song = db.song("full").unwrap();
    assert_eq!(song.status, "error");
    assert_eq!(song.title.as_deref(), Some("Harbour"));
    assert_eq!(song.folder_id.as_deref(), Some("folder"));
}

#[test]
fn unfinished_work_has_to_be_cancelled_first() {
    let (_root, db) = library();
    for (table, status) in [
        ("main.songs", "queued"),
        ("main.songs", "running"),
        ("song_renditions", "queued"),
        ("song_renditions", "running"),
        ("song_masters", "queued"),
        ("song_masters", "separating"),
        ("song_masters", "rendering"),
    ] {
        let set = |status: &str| {
            let update = format!("UPDATE {table} SET status=?1 WHERE id='full'");
            db.lock().execute(&update, [status]).unwrap();
        };
        set(status);
        let error = db.trash_song("full").unwrap_err().to_string();
        assert_eq!(
            error, "Cancel the song before deleting it",
            "{table} {status}"
        );
        set("done");
    }
    db.trash_song("full").unwrap();
}

#[test]
fn a_song_returns_without_a_folder_that_was_deleted_meanwhile() {
    let (_root, db) = library();
    db.trash_song("full").unwrap();
    db.folder_delete("folder").unwrap();
    db.restore_song("full").unwrap();
    assert_eq!(db.song("full").unwrap().folder_id, None);
    assert_eq!(db.folders().unwrap()["none"], 2);
}

#[test]
fn the_view_rejects_writing_so_that_nobody_forgets_the_trash() {
    let (_root, db) = library();
    let error = db.lock().execute("UPDATE songs SET title='x'", []);
    assert!(error.unwrap_err().to_string().contains("it is a view"));
}

#[test]
fn cleaning_up_keeps_every_file_of_the_trash() {
    let (root, db) = library();
    db.trash_song("full").unwrap();
    let songs = root.path().join("songs");
    crate::mastering::separation::discard_unused(&db).unwrap();
    drop(db);
    let db = Database::open(root.path()).unwrap();
    crate::stems::discard_leftovers(&db).unwrap();
    assert_eq!(files(&songs).len(), 5);
    assert_eq!(db.result_files(&songs).unwrap().len(), 5);
    for folder in ["stems/masters/full", "stems/projects/b"] {
        assert!(root.path().join(folder).is_dir(), "{folder}");
    }
    assert!(db.export_audio("plain", &songs.join("full.wav")).is_err());
}

#[test]
fn an_import_brings_the_trash_and_a_move_counts_its_files() {
    let (root, db) = library();
    db.trash_song("full").unwrap();
    let target = tempfile::tempdir().unwrap();
    let moved = preview_move(&db, &target.path().join("moved").to_string_lossy()).unwrap();
    assert_eq!((moved.songs, moved.files), (1, 5));

    let imported = Database::open(target.path()).unwrap();
    let songs: PathBuf = target.path().join("songs");
    let request = ImportRequest {
        root: root.path().to_string_lossy().into(),
        songs_source: None,
        songs_dir: songs.to_string_lossy().into(),
        allow_partial: false,
    };
    let seen = preview(&imported, &request).unwrap();
    assert_eq!((seen.songs, seen.files), (1, 5));
    let result = import_library(&imported, &request, &CancellationToken::new(), |_| {}).unwrap();
    assert_eq!((result.songs, result.files), (1, 5));
    assert_eq!(files(&songs), files(&root.path().join("songs")));
    assert_eq!(
        (visible(&imported), trashed(&imported)),
        (vec!["plain".into()], vec!["full".into()])
    );

    imported.restore_song("full").unwrap();
    let song = imported.song("full").unwrap();
    assert_eq!(song.renditions.len(), 2);
    assert!(song.master_path.is_some() && song.cover_path.is_some());
}

#[test]
fn a_library_with_songs_only_in_the_trash_is_not_empty() {
    let (_root, db) = library();
    let folder = tempfile::tempdir().unwrap();
    db.trash_song("full").unwrap();
    db.purge_songs(&["full".into()]).unwrap();
    db.trash_song("plain").unwrap();
    db.folder_delete("folder").unwrap();
    let request = ImportRequest {
        root: folder.path().to_string_lossy().into(),
        songs_source: None,
        songs_dir: folder.path().join("songs").to_string_lossy().into(),
        allow_partial: false,
    };
    let error = import_library(&db, &request, &CancellationToken::new(), |_| {}).unwrap_err();
    assert_eq!(error.to_string(), "import_library_not_empty");
}
