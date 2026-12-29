use crate::{
    error::{message, Result},
    types::id,
};
use rusqlite::{backup::Progress, params, Connection, OpenFlags, TransactionBehavior, MAIN_DB};
use std::{fs, path::Path};

type Migration = fn(&Connection) -> rusqlite::Result<()>;

// Append new migrations. The array position plus one is the on-disk schema version.
const MIGRATIONS: [Migration; 14] = [
    library,
    midi,
    stems,
    renditions,
    masters,
    master_curves,
    training,
    training_jobs,
    training_samples,
    training_held_out,
    master_curve_width,
    trash,
    stem_effects,
    model_runs,
];

/// Back up the old library and commit all pending migrations and version changes together.
pub(super) fn upgrade(con: &mut Connection, path: &Path, root: &Path) -> Result<()> {
    let latest = MIGRATIONS.len();
    if supported_version(con)? == latest {
        return Ok(());
    }
    let tx = con.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version = supported_version(&tx)?;
    if version < latest {
        let has_schema: bool =
            tx.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_schema)", [], |row| {
                row.get(0)
            })?;
        if version != 0 || has_schema {
            snapshot(path, root, version).map_err(|error| {
                message(format!(
                    "Could not back up the music library before migration: {error}"
                ))
            })?;
        }
    }
    for (index, migrate) in MIGRATIONS.iter().enumerate().skip(version) {
        let target = index + 1;
        migrate(&tx).map_err(|error| {
            message(format!(
                "Could not migrate the music library to schema version {target}: {error}"
            ))
        })?;
        tx.pragma_update(None, "user_version", target)?;
    }
    tx.commit()?;
    Ok(())
}

fn supported_version(con: &Connection) -> Result<usize> {
    let version: usize = con.pragma_query_value(None, "user_version", |row| row.get(0))?;
    let latest = MIGRATIONS.len();
    if version > latest {
        return Err(message(format!(
            "This music library uses database schema version {version}. This app supports up to version {latest}. Open the library with a newer version of Music Generator."
        )));
    }
    Ok(version)
}

/// Read the committed state from a second connection while the migration reserves the writer.
fn snapshot(path: &Path, root: &Path, version: usize) -> Result<()> {
    let dir = root.join("backups");
    fs::create_dir_all(&dir)?;
    let temporary = tempfile::NamedTempFile::new_in(&dir)?;
    let source = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    source.backup(MAIN_DB, temporary.path(), None::<fn(Progress)>)?;
    temporary.as_file().sync_all()?;
    temporary
        .persist_noclobber(dir.join(format!("music.db-v{version}-{}.sqlite3", id())))
        .map_err(|error| error.error)?;
    Ok(())
}

fn library(con: &Connection) -> rusqlite::Result<()> {
    con.execute_batch(include_str!("migrations/001-library.sql"))?;
    add_legacy_column(con, "songs", "folder_id", "TEXT")?;
    add_legacy_column(con, "songs", "started_at", "TEXT")?;
    add_legacy_column(con, "songs", "audio_missing", "INTEGER NOT NULL DEFAULT 0")
}

fn midi(con: &Connection) -> rusqlite::Result<()> {
    con.execute_batch("CREATE INDEX IF NOT EXISTS idx_songs_created_at ON songs(created_at)")?;
    add_legacy_column(
        con,
        "songs",
        "output_kind",
        "TEXT NOT NULL DEFAULT 'audio' CHECK (output_kind IN ('audio','midi'))",
    )
}

fn stems(con: &Connection) -> rusqlite::Result<()> {
    con.execute_batch(include_str!("migrations/003-stems.sql"))?;
    add_legacy_column(con, "stem_layers", "generated_name", "TEXT")
}

fn renditions(con: &Connection) -> rusqlite::Result<()> {
    con.execute_batch(include_str!("migrations/004-renditions.sql"))
}

fn masters(con: &Connection) -> rusqlite::Result<()> {
    con.execute_batch(include_str!("migrations/005-masters.sql"))?;
    add_legacy_column(con, "songs", "master_active", "INTEGER NOT NULL DEFAULT 1")
}

fn master_curves(con: &Connection) -> rusqlite::Result<()> {
    con.execute_batch(include_str!("migrations/006-master-curves.sql"))
}

fn training(con: &Connection) -> rusqlite::Result<()> {
    con.execute_batch(include_str!("migrations/007-training.sql"))
}

fn training_jobs(con: &Connection) -> rusqlite::Result<()> {
    con.execute_batch(include_str!("migrations/008-training-jobs.sql"))
}

fn training_samples(con: &Connection) -> rusqlite::Result<()> {
    con.execute_batch(include_str!("migrations/009-training-samples.sql"))
}

fn training_held_out(con: &Connection) -> rusqlite::Result<()> {
    con.execute_batch(include_str!("migrations/010-training-held-out.sql"))
}

/// Curves from before have no width. The step leaves an existing column alone, so its position in
/// `MIGRATIONS` may still change before a release.
fn master_curve_width(con: &Connection) -> rusqlite::Result<()> {
    add_legacy_column(con, "master_curves", "side", "REAL")
}

/// The time a song was moved to the trash. Songs in the library have none.
fn trash(con: &Connection) -> rusqlite::Result<()> {
    add_legacy_column(con, "songs", "deleted_at", "TEXT")
}

/// The effect a layer was made with, as `stems::effect::Origin`. Other layers have none.
fn stem_effects(con: &Connection) -> rusqlite::Result<()> {
    add_legacy_column(con, "stem_layers", "effect", "TEXT")
}

/// Which model ran on this computer and how it ended, see `crate::model_runs`.
fn model_runs(con: &Connection) -> rusqlite::Result<()> {
    con.execute_batch(include_str!("migrations/014-model-runs.sql"))
}

/// Unversioned builds may already have applied any of these additive changes.
fn add_legacy_column(
    con: &Connection,
    table: &str,
    name: &str,
    definition: &str,
) -> rusqlite::Result<()> {
    let exists: bool = con.query_row(
        "SELECT EXISTS(SELECT 1 FROM pragma_table_info(?1) WHERE name=?2)",
        params![table, name],
        |row| row.get(0),
    )?;
    if !exists {
        con.execute_batch(&format!(
            "ALTER TABLE {table} ADD COLUMN {name} {definition}"
        ))?;
    }
    Ok(())
}
