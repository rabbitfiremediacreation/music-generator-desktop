//! The trash of the library. A deleted song keeps its audio, cover, quality levels and masters
//! until someone deletes it permanently. Its stem projects are independent and always stay.
//!
//! Every [`Database`] has a view named `songs` that leaves the trash out and hides the table of the
//! same name. A query of `songs` therefore never finds deleted songs by accident. Writing and
//! looking after the files of all songs needs the table itself, `main.songs`.
use crate::{
    db::{safe_song_path, Database},
    error::{message, Result},
    types::now,
};
use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde::Serialize;
use std::path::Path;

pub(crate) mod commands;
#[cfg(test)]
mod tests;

/// What the trash shows of a song.
#[derive(Debug, Serialize)]
pub struct TrashedSong {
    pub id: String,
    pub title: Option<String>,
    pub caption: String,
    pub created_at: String,
    pub deleted_at: String,
    pub has_cover: bool,
}

/// Hide deleted songs from every query of `songs` on this connection.
pub(crate) fn hide(con: &Connection) -> rusqlite::Result<()> {
    con.execute_batch(
        "CREATE TEMP VIEW songs AS SELECT rowid,* FROM main.songs WHERE deleted_at IS NULL",
    )
}

/// Refuse to delete a song while it, one of its quality levels or its masters is being made.
fn ensure_finished(tx: &Transaction<'_>, id: &str) -> Result<()> {
    let status: String = tx
        .query_row("SELECT status FROM songs WHERE id=?1", [id], |row| {
            row.get(0)
        })
        .optional()?
        .ok_or_else(|| message("Song not found"))?;
    if matches!(status.as_str(), "queued" | "running")
        || crate::renditions::is_pending(tx, id)?
        || crate::mastering::store::is_pending(tx, id)?
    {
        return Err(message("Cancel the song before deleting it"));
    }
    Ok(())
}

impl Database {
    /// Move a finished song to the trash, under the same lock used by retries and worker completion.
    pub fn trash_song(&self, id: &str) -> Result<()> {
        let mut con = self.lock();
        let tx = con.transaction_with_behavior(TransactionBehavior::Immediate)?;
        ensure_finished(&tx, id)?;
        tx.execute(
            "UPDATE main.songs SET deleted_at=?2 WHERE id=?1",
            params![id, now()],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Put a song back. It has no folder if that was deleted in the meantime.
    pub fn restore_song(&self, id: &str) -> Result<()> {
        let restored = self.lock().execute(
            "UPDATE main.songs SET deleted_at=NULL WHERE id=?1 AND deleted_at IS NOT NULL",
            [id],
        )?;
        if restored == 0 {
            return Err(message("Song not found"));
        }
        Ok(())
    }

    /// All songs in the trash, the last deleted one first.
    pub fn trash(&self) -> Result<Vec<TrashedSong>> {
        let con = self.lock();
        let mut stmt = con.prepare(
            "SELECT id,title,caption,created_at,deleted_at,
                 COALESCE(json_type(result_meta,'$.cover_art')='object',0) AS has_cover
             FROM main.songs WHERE deleted_at IS NOT NULL ORDER BY deleted_at DESC,rowid DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(TrashedSong {
                id: row.get("id")?,
                title: row.get("title")?,
                caption: row.get("caption")?,
                created_at: row.get("created_at")?,
                deleted_at: row.get("deleted_at")?,
                has_cover: row.get("has_cover")?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Permanently delete these songs of the trash. One that fails stays there and does not stop
    /// the others. Returns the first failure.
    pub fn purge_songs(&self, ids: &[String]) -> Result<()> {
        ids.iter()
            .map(|id| self.purge_song(id))
            .fold(Ok(()), Result::and)
    }

    /// Permanently delete a song of the trash with all files that belong to it.
    fn purge_song(&self, id: &str) -> Result<()> {
        let songs_dir = self.settings()?.songs_dir;
        let songs_dir = Path::new(&songs_dir);
        let mut con = self.lock();
        let tx = con.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let (file, has_cover): (Option<String>, bool) = tx
            .query_row(
                "SELECT iif(audio_missing,NULL,file),COALESCE(json_type(result_meta,'$.cover_art')='object',0)
                 FROM main.songs WHERE id=?1 AND deleted_at IS NOT NULL",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| message("Song not found"))?;
        let mut files = crate::renditions::remove(&tx, id)?;
        files.extend(crate::mastering::store::remove(&tx, id)?);
        files.extend(file);
        tx.execute("DELETE FROM main.songs WHERE id=?1", [id])?;
        for file in files {
            crate::mastering::store::remove_file(&safe_song_path(songs_dir, &file)?)?;
        }
        tx.commit()?;
        drop(con);
        if let Some(cover) = crate::cover_art::output_path(songs_dir, id, has_cover) {
            if let Err(error) = std::fs::remove_file(cover) {
                tracing::warn!(%error, "Could not remove deleted song's cover art");
            }
        }
        crate::audio_export::remove_cached(&self.root, id);
        crate::mastering::separation::discard_unused(self)
    }
}
