use music_generator::{db::Database, types::OutputKind};
use rusqlite::Connection;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Barrier,
    thread,
};

// Unmodified schema.sql from the v0.2.0 release tag.
const RELEASE_SCHEMA: &str = include_str!("fixtures/schema-v0.2.0.sql");
// Unmodified schema.sql from 9bf7e91, before generated_name was added.
const STEMS_SCHEMA: &str = include_str!("fixtures/schema-unversioned-stems.sql");

/// The schema version of this build.
const LATEST: i32 = 14;

fn version(db: &Connection) -> i32 {
    db.pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap()
}

fn backups(root: &Path) -> Vec<PathBuf> {
    let dir = root.join("backups");
    if !dir.exists() {
        return Vec::new();
    }
    fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect()
}

#[test]
fn opens_a_v020_library_and_keeps_a_pre_migration_snapshot_of_its_wal() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("music.db");
    let old = Connection::open(&path).unwrap();
    old.execute_batch(RELEASE_SCHEMA).unwrap();
    old.execute_batch(
        "PRAGMA wal_autocheckpoint=0;
         PRAGMA wal_checkpoint(TRUNCATE);
         INSERT INTO folders VALUES ('album','Release library','2025-01-01');
         INSERT INTO settings VALUES ('expert_mode','true');
         INSERT INTO songs (id,group_id,created_at,status,message,title,caption,seed,params,favorite,folder_id)
         VALUES ('old','group','2025-01-01','running','In progress','Original','Prompt',42,'{}',1,'album');",
    )
    .unwrap();
    assert!(fs::metadata(path.with_extension("db-wal")).unwrap().len() > 0);

    let library = Database::open(root.path()).unwrap();
    let song = library.song("old").unwrap();
    assert_eq!(song.title.as_deref(), Some("Original"));
    assert!(song.favorite);
    assert_eq!(song.folder_id.as_deref(), Some("album"));
    assert_eq!(song.output_kind, OutputKind::Audio);
    assert_eq!(song.status, "queued");
    assert!(library.settings().unwrap().expert_mode);
    assert_eq!(version(&old), LATEST);

    let copies = backups(root.path());
    assert_eq!(copies.len(), 1);
    let restore_dir = tempfile::tempdir().unwrap();
    let restore_path = restore_dir.path().join("music.db");
    fs::copy(&copies[0], &restore_path).unwrap();
    let snapshot = Connection::open(restore_path).unwrap();
    assert_eq!(version(&snapshot), 0);
    let integrity: String = snapshot
        .pragma_query_value(None, "integrity_check", |row| row.get(0))
        .unwrap();
    assert_eq!(integrity, "ok");
    let saved_status: String = snapshot
        .query_row("SELECT status FROM songs WHERE id='old'", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(saved_status, "running");
    assert!(snapshot.prepare("SELECT output_kind FROM songs").is_err());
    assert!(snapshot.prepare("SELECT id FROM stem_jobs").is_err());

    drop(library);
    Database::open(root.path()).unwrap();
    assert_eq!(backups(root.path()), copies);
}

#[test]
fn unversioned_stem_builds_keep_midi_and_stem_data_with_or_without_the_last_column() {
    for has_generated_name in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let old = Connection::open(root.path().join("music.db")).unwrap();
        old.execute_batch(STEMS_SCHEMA).unwrap();
        old.execute_batch(
            "INSERT INTO songs (id,group_id,created_at,status,caption,seed,params,output_kind)
             VALUES ('midi','group','2025-01-01','done','Prompt',42,'{}','midi');
             INSERT INTO stem_sources VALUES ('source','midi','{}');
             INSERT INTO stem_jobs (id,source_id,request,status,phase,created_at)
             VALUES ('project','source','{\"preview\":false}','done','done','2025-01-01');
             INSERT INTO stem_layers (id,project_id,source_id,created_at)
             VALUES ('layer','project','source','2025-01-01');",
        )
        .unwrap();
        if has_generated_name {
            old.execute_batch(
                "ALTER TABLE stem_layers ADD COLUMN generated_name TEXT;
                 UPDATE stem_layers SET generated_name='Recorded layer';",
            )
            .unwrap();
        }
        assert_eq!(version(&old), 0);

        let library = Database::open(root.path()).unwrap();
        let song = library.song("midi").unwrap();
        assert_eq!(song.output_kind, OutputKind::Midi);
        assert_eq!(song.stem_project_count, 1);
        let name: Option<String> = old
            .query_row(
                "SELECT generated_name FROM stem_layers WHERE id='layer'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(
            name.as_deref(),
            has_generated_name.then_some("Recorded layer")
        );
        assert_eq!(version(&old), LATEST);
        assert_eq!(backups(root.path()).len(), 1);
    }
}

#[test]
fn a_newer_library_is_rejected_before_schema_changes_or_job_recovery() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("music.db");
    let future = Connection::open(&path).unwrap();
    future
        .execute_batch(
            "CREATE TABLE songs (id TEXT PRIMARY KEY, status TEXT, message TEXT);
             INSERT INTO songs VALUES ('future-song','running','Keep this');
             PRAGMA user_version=999;",
        )
        .unwrap();
    let before = fs::read(&path).unwrap();

    let error = Database::open(root.path()).err().unwrap().to_string();
    assert!(error.contains("database schema version 999"), "{error}");
    assert!(
        error.contains("newer version of Music Generator"),
        "{error}"
    );
    assert_eq!(fs::read(path).unwrap(), before);
    assert_eq!(version(&future), 999);
    assert!(backups(root.path()).is_empty());
}

#[test]
fn a_versioned_library_backs_up_its_own_version_before_applying_pending_steps() {
    let root = tempfile::tempdir().unwrap();
    let old = Connection::open(root.path().join("music.db")).unwrap();
    let (midi_schema, _) = STEMS_SCHEMA
        .split_once("CREATE TABLE IF NOT EXISTS stem_models")
        .unwrap();
    old.execute_batch(midi_schema).unwrap();
    old.pragma_update(None, "user_version", 2).unwrap();

    Database::open(root.path()).unwrap();
    assert_eq!(version(&old), LATEST);
    old.prepare("SELECT generated_name,effect FROM stem_layers")
        .unwrap();
    let copies = backups(root.path());
    assert_eq!(copies.len(), 1);
    let snapshot = Connection::open(&copies[0]).unwrap();
    assert_eq!(version(&snapshot), 2);
    assert!(snapshot.prepare("SELECT id FROM stem_layers").is_err());
}

#[test]
fn backup_failure_prevents_schema_changes_and_a_retry_can_upgrade() {
    let root = tempfile::tempdir().unwrap();
    let old = Connection::open(root.path().join("music.db")).unwrap();
    old.execute_batch(RELEASE_SCHEMA).unwrap();
    let blocking_file = root.path().join("backups");
    fs::write(&blocking_file, "An existing file").unwrap();

    let error = Database::open(root.path()).err().unwrap().to_string();
    assert!(
        error.contains("Could not back up the music library"),
        "{error}"
    );
    assert_eq!(version(&old), 0);
    assert!(old.prepare("SELECT output_kind FROM songs").is_err());
    assert!(old.prepare("SELECT id FROM stem_jobs").is_err());

    fs::remove_file(blocking_file).unwrap();
    Database::open(root.path()).unwrap();
    assert_eq!(version(&old), LATEST);
    assert_eq!(backups(root.path()).len(), 1);
}

#[test]
fn a_failed_later_step_rolls_back_all_ddl_and_versions_but_keeps_the_snapshot() {
    let root = tempfile::tempdir().unwrap();
    let old = Connection::open(root.path().join("music.db")).unwrap();
    old.execute_batch(RELEASE_SCHEMA).unwrap();
    old.execute_batch(
        "PRAGMA journal_mode=DELETE;
         CREATE TABLE stem_jobs (id TEXT PRIMARY KEY);",
    )
    .unwrap();

    let error = Database::open(root.path()).err().unwrap().to_string();
    assert!(error.contains("schema version 3"), "{error}");
    assert_eq!(version(&old), 0);
    assert!(old.prepare("SELECT output_kind FROM songs").is_err());
    assert!(old.prepare("SELECT model FROM stem_models").is_err());
    let copies = backups(root.path());
    assert_eq!(copies.len(), 1);
    let snapshot = Connection::open(&copies[0]).unwrap();
    assert_eq!(version(&snapshot), 0);
    snapshot.prepare("SELECT id FROM stem_jobs").unwrap();
}

#[test]
fn simultaneous_openers_upgrade_only_once_and_fresh_libraries_skip_backups() {
    for existing in [false, true] {
        let root = tempfile::tempdir().unwrap();
        if existing {
            let old = Connection::open(root.path().join("music.db")).unwrap();
            old.execute_batch(RELEASE_SCHEMA).unwrap();
            old.pragma_update(None, "journal_mode", "DELETE").unwrap();
        }
        let gate = Barrier::new(3);
        let path = root.path();
        thread::scope(|scope| {
            let open = || {
                gate.wait();
                Database::open(path).unwrap();
            };
            let first = scope.spawn(open);
            let second = scope.spawn(open);
            gate.wait();
            first.join().unwrap();
            second.join().unwrap();
        });
        let current = Connection::open(root.path().join("music.db")).unwrap();
        assert_eq!(version(&current), LATEST);
        let journal: String = current
            .pragma_query_value(None, "journal_mode", |row| row.get(0))
            .unwrap();
        assert_eq!(journal, "wal");
        assert_eq!(backups(root.path()).len(), usize::from(existing));
    }
}

#[test]
fn a_library_with_masters_gains_the_curves_and_keeps_its_masters() {
    let root = tempfile::tempdir().unwrap();
    Database::open(root.path()).unwrap();
    let old = Connection::open(root.path().join("music.db")).unwrap();
    old.execute_batch(
        r#"DROP TABLE master_curves;
           DROP TABLE training_samples;
           DROP TABLE training_held_out;
           DROP TABLE training_checkpoints;
           DROP TABLE training_losses;
           DROP TABLE training_jobs;
           DROP TABLE training_clips;
           DROP TABLE training_recordings;
           DROP TABLE training_datasets;
           PRAGMA user_version=5;
           INSERT INTO songs (id,group_id,created_at,status,caption,seed,params,file)
           VALUES ('song','group','2026-01-01','done','Prompt',42,'{}','song.wav');
           INSERT INTO song_masters (id,song_id,source,options,status,file,created_at)
           VALUES ('done','song','other.wav','{"preset":"warm","style":"pop","tracks":true}','done','done.master.wav','2026-01-01'),
                  ('waiting','song','song.wav','{"tracks":false}','queued',NULL,'2026-01-02');"#,
    )
    .unwrap();
    let masters = |con: &Connection| -> Vec<(String, String, String)> {
        let mut stmt = con
            .prepare("SELECT id,options,status FROM song_masters ORDER BY id")
            .unwrap();
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)));
        rows.unwrap().map(Result::unwrap).collect()
    };
    let before = masters(&old);

    let library = Database::open(root.path()).unwrap();
    assert_eq!(version(&old), LATEST);
    old.prepare("SELECT id,name,levels,created_at,side FROM master_curves")
        .unwrap();
    assert_eq!(masters(&old), before);
    assert_eq!(library.song("song").unwrap().master.unwrap().id, "waiting");

    let copies = backups(root.path());
    assert_eq!(copies.len(), 1);
    let snapshot = Connection::open(&copies[0]).unwrap();
    assert_eq!(version(&snapshot), 5);
    assert_eq!(masters(&snapshot), before);
    assert!(snapshot.prepare("SELECT id FROM master_curves").is_err());
}

#[test]
fn a_library_gains_empty_training_datasets_and_keeps_its_songs() {
    let root = tempfile::tempdir().unwrap();
    Database::open(root.path()).unwrap();
    let old = Connection::open(root.path().join("music.db")).unwrap();
    old.execute_batch(
        "DROP TABLE training_samples;
         DROP TABLE training_held_out;
         DROP TABLE training_checkpoints;
         DROP TABLE training_losses;
         DROP TABLE training_jobs;
         DROP TABLE training_clips;
         DROP TABLE training_recordings;
         DROP TABLE training_datasets;
         PRAGMA user_version=6;
         INSERT INTO songs (id,group_id,created_at,status,caption,seed,params,file)
         VALUES ('song','group','2026-01-01','done','Prompt',42,'{}','song.wav');",
    )
    .unwrap();

    let library = Database::open(root.path()).unwrap();
    assert_eq!(version(&old), LATEST);
    assert_eq!(library.song("song").unwrap().caption, "Prompt");
    for table in ["training_datasets", "training_recordings", "training_clips"] {
        let rows: i64 = old
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(rows, 0, "{table}");
    }

    let copies = backups(root.path());
    assert_eq!(copies.len(), 1);
    assert_eq!(version(&Connection::open(&copies[0]).unwrap()), 6);
}

#[test]
fn a_library_with_datasets_gains_the_trainings_and_keeps_its_datasets() {
    let root = tempfile::tempdir().unwrap();
    Database::open(root.path()).unwrap();
    let old = Connection::open(root.path().join("music.db")).unwrap();
    old.execute_batch(
        "DROP TABLE training_samples;
         DROP TABLE training_held_out;
         DROP TABLE training_checkpoints;
         DROP TABLE training_losses;
         DROP TABLE training_jobs;
         PRAGMA user_version=7;
         INSERT INTO training_datasets (id,name,created_at) VALUES ('set','Night songs','2026-01-01');",
    )
    .unwrap();

    let library = Database::open(root.path()).unwrap();
    assert_eq!(version(&old), LATEST);
    assert_eq!(library.training_dataset("set").unwrap().name, "Night songs");
    for table in ["training_jobs", "training_checkpoints", "training_losses"] {
        let rows: i64 = old
            .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(rows, 0, "{table}");
    }
    let copies = backups(root.path());
    assert_eq!(copies.len(), 1);
    assert_eq!(version(&Connection::open(&copies[0]).unwrap()), 7);
}

#[test]
fn a_library_with_trainings_gains_empty_comparisons_and_keeps_its_trainings() {
    let root = tempfile::tempdir().unwrap();
    Database::open(root.path()).unwrap();
    let old = Connection::open(root.path().join("music.db")).unwrap();
    old.execute_batch(
        "DROP TABLE training_samples;
         DROP TABLE training_held_out;
         PRAGMA user_version=8;
         INSERT INTO training_datasets (id,name,created_at) VALUES ('set','Night songs','2026-01-01');
         INSERT INTO training_jobs (id,dataset_id,trainer,options,status,created_at,queued_at)
         VALUES ('job','set','ace-step','{}','done','2026-01-01','2026-01-01');",
    )
    .unwrap();

    Database::open(root.path()).unwrap();
    assert_eq!(version(&old), LATEST);
    let count = |table: &str| -> i64 {
        let query = format!("SELECT COUNT(*) FROM {table}");
        old.query_row(&query, [], |row| row.get(0)).unwrap()
    };
    assert_eq!((count("training_jobs"), count("training_samples")), (1, 0));
    assert_eq!(
        version(&Connection::open(&backups(root.path())[0]).unwrap()),
        8
    );
}

#[test]
fn a_library_with_trainings_gains_held_out_losses_and_keeps_its_trainings() {
    let root = tempfile::tempdir().unwrap();
    Database::open(root.path()).unwrap();
    let old = Connection::open(root.path().join("music.db")).unwrap();
    old.execute_batch(
        "DROP TABLE training_held_out;
         PRAGMA user_version=9;
         INSERT INTO training_datasets (id,name,created_at) VALUES ('set','Night songs','2026-01-01');
         INSERT INTO training_jobs (id,dataset_id,trainer,options,status,created_at,queued_at)
         VALUES ('job','set','ace-step','{}','done','2026-01-01','2026-01-01');
         INSERT INTO training_losses (job_id,step,loss) VALUES ('job',4,0.5);",
    )
    .unwrap();

    Database::open(root.path()).unwrap();
    assert_eq!(version(&old), LATEST);
    let count = |table: &str| -> i64 {
        let query = format!("SELECT COUNT(*) FROM {table}");
        old.query_row(&query, [], |row| row.get(0)).unwrap()
    };
    assert_eq!(
        (
            count("training_jobs"),
            count("training_losses"),
            count("training_held_out")
        ),
        (1, 1, 0)
    );
    assert_eq!(
        version(&Connection::open(&backups(root.path())[0]).unwrap()),
        9
    );
}

#[test]
fn a_library_with_own_curves_gains_their_width_and_keeps_the_curves() {
    let root = tempfile::tempdir().unwrap();
    Database::open(root.path()).unwrap();
    let old = Connection::open(root.path().join("music.db")).unwrap();
    old.execute_batch(
        "ALTER TABLE master_curves DROP COLUMN side;
         PRAGMA user_version=10;
         INSERT INTO master_curves (id,name,levels,created_at) VALUES ('mine','Mine','[]','2026-01-01');",
    )
    .unwrap();

    Database::open(root.path()).unwrap();
    assert_eq!(version(&old), LATEST);
    let curve: (String, String, Option<f64>) = old
        .query_row("SELECT name,levels,side FROM master_curves", [], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .unwrap();
    assert_eq!(curve, ("Mine".into(), "[]".into(), None));
    assert_eq!(
        version(&Connection::open(&backups(root.path())[0]).unwrap()),
        10
    );
}

#[test]
fn a_library_gains_an_empty_trash_and_keeps_its_songs() {
    let root = tempfile::tempdir().unwrap();
    Database::open(root.path()).unwrap();
    let old = Connection::open(root.path().join("music.db")).unwrap();
    old.execute_batch(
        "ALTER TABLE songs DROP COLUMN deleted_at;
         PRAGMA user_version=11;
         INSERT INTO songs (id,group_id,created_at,status,caption,seed,params,file)
         VALUES ('song','group','2026-01-01','done','Prompt',42,'{}','song.wav');
         INSERT INTO song_renditions (id,song_id,steps,status,file,created_at)
         VALUES ('song','song',16,'done','song.wav','2026-01-01');",
    )
    .unwrap();

    let library = Database::open(root.path()).unwrap();
    assert_eq!(version(&old), LATEST);
    assert!(library.trash().unwrap().is_empty());
    assert_eq!(library.song("song").unwrap().renditions.len(), 1);
    library.trash_song("song").unwrap();
    drop(library);

    let library = Database::open(root.path()).unwrap();
    assert!(library.song("song").is_err());
    library.restore_song("song").unwrap();
    assert_eq!(library.song("song").unwrap().renditions.len(), 1);
    let copies = backups(root.path());
    assert_eq!(copies.len(), 1);
    assert_eq!(version(&Connection::open(&copies[0]).unwrap()), 11);
}

#[test]
fn a_library_gains_track_effects_and_keeps_its_replaced_tracks() {
    let root = tempfile::tempdir().unwrap();
    Database::open(root.path()).unwrap();
    let old = Connection::open(root.path().join("music.db")).unwrap();
    old.execute_batch(
        r#"ALTER TABLE stem_layers DROP COLUMN effect;
           PRAGMA user_version=12;
           INSERT INTO songs (id,group_id,created_at,status,caption,seed,params,deleted_at)
           VALUES ('kept','group','2026-01-01','done','Prompt',42,'{}',NULL),
                  ('trashed','group','2026-01-01','done','Prompt',42,'{}','2026-01-02');
           INSERT INTO stem_sources VALUES ('source','kept','{}'),('hidden','trashed','{}');
           INSERT INTO stem_jobs (id,source_id,request,status,phase,created_at)
           VALUES ('project','source','{"preview":false}','done','done','2026-01-01'),
                  ('other','hidden','{"preview":false}','done','done','2026-01-01');
           INSERT INTO stem_layers (id,project_id,source_id,created_at,generated_name)
           VALUES ('repair','project','source','2026-01-01',NULL),
                  ('unused','project','source','2026-01-02','Recorded layer'),
                  ('hidden','other','hidden','2026-01-03',NULL);
           INSERT INTO stem_mixes (id,project_id,name,data,updated_at)
           VALUES ('mix','project','Mix','{"tracks":[{"replacement":"layer_repair"}]}','2026-01-01');"#,
    )
    .unwrap();
    let rows = |con: &Connection, query: &str| -> Vec<(String, Option<String>)> {
        let mut stmt = con.prepare(query).unwrap();
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
        rows.unwrap().map(Result::unwrap).collect()
    };
    let content = |con: &Connection| {
        (
            rows(con, "SELECT id,generated_name FROM stem_layers ORDER BY id"),
            rows(con, "SELECT id,data FROM stem_mixes"),
        )
    };
    let before = content(&old);

    let library = Database::open(root.path()).unwrap();
    assert_eq!(version(&old), LATEST);
    assert_eq!(content(&old), before);
    assert_eq!(before.0.len(), 3);
    let effects = rows(&old, "SELECT id,effect FROM stem_layers");
    assert!(effects.iter().all(|(_, effect)| effect.is_none()));
    library.restore_song("trashed").unwrap();
    assert_eq!(library.song("trashed").unwrap().stem_project_count, 1);
    let copies = backups(root.path());
    assert_eq!(copies.len(), 1);
    let snapshot = Connection::open(&copies[0]).unwrap();
    assert_eq!(version(&snapshot), 12);
    assert_eq!(content(&snapshot), before);
}
