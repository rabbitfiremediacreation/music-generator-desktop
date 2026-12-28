//! Additional renditions of a finished song: the same music with another number of steps.
//! `songs.file` always names the active rendition, so playback, export, remix and stem
//! separation use it without knowing about the others.
use crate::{
    db::{safe_song_path, Database},
    error::{message, Error, Result},
    flash::Sampler,
    state::AppState,
    types::{id, now, Song},
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};

#[cfg(test)]
mod tests;

/// Steps of the levels offered for an existing song: standard, high, very high and ultra.
/// They count for the default method; others take as many steps as cost the same.
const STEPS: [u32; 4] = [16, 24, 32, 100];
/// The cover belongs to the song and may have changed since a rendition was made.
const SONG_METADATA: [&str; 2] = ["cover_art", "cover_art_error"];
/// Columns of one rendition as the interface sees it, for `json_object` inside a query of `songs`.
/// All renditions of a song share its method.
pub(crate) const SUMMARY: &str = "'id',id,'steps',steps,'status',status,'error',error,\
     'sampler',json_extract(songs.params,'$.flash.sampler')";

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Rendition {
    pub id: String,
    pub steps: u32,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl Rendition {
    /// Whether the worker has or will get it.
    pub(crate) fn is_pending(&self) -> bool {
        matches!(self.status.as_str(), "queued" | "running")
    }
}

/// The steps an existing song can be rendered with by this method, from standard to ultra.
pub(crate) fn levels(sampler: Sampler) -> [u32; 4] {
    STEPS.map(|steps| sampler.equivalent(steps))
}

/// Whether `steps` is one of the levels for the method the song was rendered with.
fn is_level(song: &Song, steps: u32) -> bool {
    let sampler = Sampler::deserialize(&song.params["flash"]["sampler"]).unwrap_or_default();
    levels(sampler).contains(&steps)
}

pub(crate) fn cancel(state: &AppState, id: &str) -> Result<bool> {
    state
        .runtime
        .cancel_song(id, || state.db.cancel_rendition(id))
}

/// Choose the rendition that playback and everything made from the song use.
pub(crate) fn select(state: &AppState, song: &str, steps: u32) -> Result<()> {
    state
        .runtime
        .update_preferences(|| state.db.select_rendition(song, steps))
}

/// Only complete songs of the engine repeat exactly. A retake also depends on its source.
pub(crate) fn ensure_repeatable(song: &Song) -> Result<()> {
    let flash = song.result_meta.as_ref().map(|meta| &meta["flash"]);
    let repeatable = song.status == "done"
        && !song.audio_missing
        && flash.is_some_and(|flash| flash.is_object() && flash["draft"] != true)
        && song.params["flash"]["retake"].is_null();
    repeatable
        .then_some(())
        .ok_or_else(|| message("flash_quality_unavailable"))
}

/// Only the same music in another quality may join a song. `music` identifies its music tokens.
/// An engine may tell a finished score with or without its last line break.
pub(crate) fn ensure_same_music(song: &Song, music: &str, rendered: &Value) -> Result<()> {
    let original = song.result_meta.as_ref().unwrap_or(&Value::Null);
    let length = |meta: &Value| meta["duration"].as_f64().unwrap_or_default();
    let score = |meta: &Value| meta["flash"]["score"].as_str().map(|s| s.trim().to_owned());
    let same = rendered["flash"]["music"] == music
        && original["flash"]["plan"] == rendered["flash"]["plan"]
        && score(original) == score(rendered)
        && (length(original) - length(rendered)).abs() < 0.1;
    same.then_some(())
        .ok_or_else(|| message("flash_quality_changed"))
}

/// Make a finished rendition the file and the facts of its song.
fn activate(con: &Connection, song: &str, steps: u32) -> Result<()> {
    let (file, rendered): (String, String) = con
        .query_row(
            "SELECT file,result_meta FROM song_renditions WHERE song_id=?1 AND steps=?2 AND status='done'",
            params![song, steps],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?
        .ok_or_else(|| message("flash_quality_missing"))?;
    let current: Option<String> =
        con.query_row("SELECT result_meta FROM songs WHERE id=?1", [song], |row| {
            row.get(0)
        })?;
    let mut meta: Value = current
        .as_deref()
        .map_or(Ok(serde_json::json!({})), serde_json::from_str)?;
    let rendered: serde_json::Map<String, Value> = serde_json::from_str(&rendered)?;
    for (key, value) in rendered {
        if !SONG_METADATA.contains(&key.as_str()) {
            meta[key] = value;
        }
    }
    con.execute(
        "UPDATE main.songs SET file=?2,result_meta=?3,audio_missing=0,
             params=json_set(params,'$.inference_steps',?4) WHERE id=?1",
        params![song, file, meta.to_string(), steps],
    )?;
    Ok(())
}

impl Database {
    /// Queue a song for another number of steps. A failed attempt may be repeated.
    pub(crate) fn enqueue_rendition(&self, song: &Song, steps: u32) -> Result<()> {
        if !is_level(song, steps) {
            return Err(message("flash_quality_unavailable"));
        }
        let mut con = self.lock();
        let tx = con.transaction()?;
        tx.execute(
            "INSERT INTO song_renditions(id,song_id,steps,status,file,result_meta,created_at,finished_at)
             SELECT id,id,json_extract(params,'$.inference_steps'),'done',file,result_meta,created_at,finished_at
             FROM songs WHERE id=?1 AND NOT EXISTS(SELECT 1 FROM song_renditions WHERE song_id=?1)",
            [&song.id],
        )?;
        let queued = tx.execute(
            "INSERT INTO song_renditions(id,song_id,steps,status,created_at) VALUES(?1,?2,?3,'queued',?4)
             ON CONFLICT(song_id,steps) DO UPDATE
                 SET status='queued',error=NULL,created_at=excluded.created_at,finished_at=NULL
                 WHERE status IN ('error','cancelled')",
            params![id(), song.id, steps, now()],
        )?;
        if queued != 1 {
            return Err(message("flash_quality_exists"));
        }
        tx.commit()?;
        Ok(())
    }

    /// The song and the steps of a claimed rendition.
    pub(crate) fn rendition(&self, id: &str) -> Result<(Song, u32)> {
        let (song, steps): (String, u32) = self.lock().query_row(
            "SELECT song_id,steps FROM song_renditions WHERE id=?1 AND status='running'",
            [id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        Ok((self.song(&song)?, steps))
    }

    /// Store the result. The song uses its best rendition from now on.
    pub(crate) fn finish_rendition(&self, id: &str, file: &str, meta: &Value) -> Result<bool> {
        let mut con = self.lock();
        let tx = con.transaction()?;
        let stored = tx.execute(
            "UPDATE song_renditions SET status='done',file=?2,result_meta=?3,finished_at=?4
             WHERE id=?1 AND status='running'",
            params![id, file, meta.to_string(), now()],
        )? == 1;
        if stored {
            let (song, best): (String, u32) = tx.query_row(
                "SELECT song_id,MAX(steps) FROM song_renditions WHERE status='done'
                     AND song_id=(SELECT song_id FROM song_renditions WHERE id=?1)",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            activate(&tx, &song, best)?;
        }
        tx.commit()?;
        Ok(stored)
    }

    pub(crate) fn fail_rendition(&self, id: &str, error: &Error) -> Result<()> {
        let (status, text) = match error {
            Error::Cancelled => ("cancelled", None),
            error => ("error", Some(error.to_string())),
        };
        self.lock().execute(
            "UPDATE song_renditions SET status=?2,error=?3,finished_at=?4 WHERE id=?1 AND status='running'",
            params![id, status, text, now()],
        )?;
        Ok(())
    }

    pub(crate) fn cancel_rendition(&self, id: &str) -> Result<bool> {
        Ok(self.lock().execute(
            "UPDATE song_renditions SET status='cancelled',finished_at=?2
             WHERE id=?1 AND status IN ('queued','running')",
            params![id, now()],
        )? == 1)
    }

    /// Use another finished rendition for playback and everything made from this song.
    pub(crate) fn select_rendition(&self, song: &str, steps: u32) -> Result<()> {
        let songs_dir = self.settings()?.songs_dir;
        let mut con = self.lock();
        let tx = con.transaction()?;
        activate(&tx, song, steps)?;
        let file: String = tx.query_row("SELECT file FROM songs WHERE id=?1", [song], |row| {
            row.get(0)
        })?;
        if !safe_song_path(Path::new(&songs_dir), &file)?.is_file() {
            return Err(message("flash_quality_missing"));
        }
        tx.commit()?;
        Ok(())
    }

    /// Existing files of all renditions, for copying and moving the library.
    pub(crate) fn rendition_files(&self, root: &Path) -> Result<Vec<PathBuf>> {
        let con = self.lock();
        let mut stmt = con.prepare("SELECT file FROM song_renditions WHERE status='done'")?;
        let files = stmt
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(files
            .iter()
            .filter_map(|file| safe_song_path(root, file).ok())
            .filter(|path| path.is_file())
            .collect())
    }
}

/// Whether the worker has or will get a rendition of this song.
pub(crate) fn is_pending(con: &Connection, song: &str) -> rusqlite::Result<bool> {
    con.query_row(
        "SELECT EXISTS(SELECT 1 FROM song_renditions WHERE song_id=?1 AND status IN ('queued','running'))",
        [song],
        |row| row.get(0),
    )
}

/// Forget the renditions of a deleted song. Returns the files that belonged to them.
pub(crate) fn remove(con: &Connection, song: &str) -> Result<Vec<String>> {
    let mut stmt = con.prepare("DELETE FROM song_renditions WHERE song_id=?1 RETURNING file")?;
    let files = stmt
        .query_map([song], |row| row.get::<_, Option<String>>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(files.into_iter().flatten().collect())
}
