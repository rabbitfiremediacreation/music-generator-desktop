//! Masters in the library. Each belongs to one original file, so every quality level has its own.
use super::{
    effect::{Effect, Recipe},
    Options, Treatment, Way,
};
use crate::{
    db::{safe_song_path, Database},
    error::{message, Error, Result},
    types::{id, now, Song},
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

#[cfg(test)]
mod tests;

/// The states in which the worker has or will get a master.
const ACTIVE: &str = "('queued','separating','rendering')";
/// One master as the interface and agents see it, for a query of `song_masters`. Of an effect it
/// only holds the name, as its settings can be large.
pub(crate) const SUMMARY: &str = "json_object('id',id,'options',json_remove(options,'$.effect'),\
     'effect',json_extract(options,'$.effect.name'),'status',status,'error',error,\
     'finished_at',finished_at,'file',file,'result',json(result))";

/// How a finished master was made. Loudness is in LUFS and missing for silence. Masters from
/// before loudness targets lack the rest.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Outcome {
    pub options: Options,
    pub way: Way,
    pub loudness_before: Option<f64>,
    pub loudness_after: Option<f64>,
    /// In dBTP.
    #[serde(default)]
    pub true_peak: Option<f64>,
    /// Estimated decibels by which the limiting lowered the loudest hundredth of the song.
    #[serde(default)]
    pub limiting: Option<f64>,
    /// Estimated decibels by which the limiting lowered the highest peak.
    #[serde(default)]
    pub deepest: Option<f64>,
    /// The limiting is deep enough to be heard as distortion or pumping.
    #[serde(default)]
    pub audible: bool,
    /// How the master ended up against its loudness target. Missing for the loudness of the preset.
    #[serde(default)]
    pub reach: Option<Reach>,
    /// The settings each separated track got, proposed or chosen. Silent tracks have none.
    #[serde(default)]
    pub treatment: Option<Treatment>,
    /// The name of the effect it was made with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect: Option<String>,
    /// Why the requested separated tracks were not used, see `Way::Fallback`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback: Option<String>,
}

/// How a master ended up against its loudness target.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Reach {
    /// Within half a LU.
    Reached,
    /// Quieter, because the target needs deeper limiting than any target may use.
    Capped,
    /// Quieter or louder for another reason, or not measurable at all, as with silence.
    Missed,
}

/// The latest mastering run of a file. A finished master stays in use until the next one is done.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Master {
    pub id: String,
    pub options: Options,
    /// The name of the chosen effect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect: Option<String>,
    pub status: String,
    pub error: Option<String>,
    pub finished_at: Option<String>,
    pub result: Option<Outcome>,
    #[serde(default, skip_serializing)]
    pub file: Option<String>,
}

impl Master {
    /// Whether the worker has or will get it.
    pub(crate) fn is_pending(&self) -> bool {
        matches!(self.status.as_str(), "queued" | "separating" | "rendering")
    }

    /// The finished file. Without it there is no result to offer either.
    pub(crate) fn locate(&mut self, songs: &Path) -> Option<String> {
        let path = self
            .file
            .as_deref()
            .and_then(|file| safe_song_path(songs, file).ok())
            .filter(|path| path.is_file());
        if path.is_none() {
            self.result = None;
        }
        path.map(|path| path.to_string_lossy().into())
    }
}

/// A master of any quality level of a song, with the steps of that level.
#[derive(Serialize)]
pub(crate) struct LevelMaster {
    pub steps: Option<u32>,
    #[serde(flatten)]
    pub master: Master,
}

/// A claimed run with everything the worker needs.
pub(crate) struct Job {
    pub song: Song,
    pub source: PathBuf,
    /// The name of the new master, which the current one does not use.
    pub file: String,
    pub options: Options,
    pub effect: Option<Effect>,
}

/// The two names a master takes in turns. A crash therefore leaves nothing behind that the next
/// attempt does not replace.
fn names(id: &str) -> [String; 2] {
    ["master", "remaster"].map(|kind| format!("{id}.{kind}.wav"))
}

/// Where a file grows until it gets its name.
pub(crate) fn part(file: &str) -> String {
    format!("{file}.part")
}

/// Everything in the song folder that belongs to a master, including what a crash may have left.
fn belongings(id: &str, file: Option<String>) -> Vec<String> {
    let names = names(id);
    let parts = names.each_ref().map(|name| part(name));
    file.into_iter().chain(names).chain(parts).collect()
}

impl Database {
    /// Queue the active file of a finished song. The finished master stays until the new one is
    /// done. The job keeps the values of an own curve, so it no longer depends on the stored one.
    pub(crate) fn enqueue_master(&self, song: &str, recipe: impl Into<Recipe>) -> Result<()> {
        let Recipe { options, effect } = recipe.into();
        let options = self.resolve_curve(options)?;
        if !options.valid() {
            return Err(message("stem_parameters"));
        }
        let song = self.song(song)?;
        if song.status != "done" || song.audio_path().is_none() {
            return Err(message("Song audio is unavailable"));
        }
        let queued = self.lock().execute(
            &format!(
                "INSERT INTO song_masters(id,song_id,source,options,status,created_at)
                 VALUES(?1,?2,?3,?4,'queued',?5)
                 ON CONFLICT(song_id,source) DO UPDATE SET options=excluded.options,
                     status='queued',error=NULL,created_at=excluded.created_at
                     WHERE status NOT IN {ACTIVE}"
            ),
            params![
                id(),
                song.id,
                song.file,
                serde_json::to_string(&Recipe { options, effect })?,
                now()
            ],
        )?;
        if queued == 0 {
            return Err(message("master_running"));
        }
        Ok(())
    }

    /// `options` as a master of `song` would use them. Fails if they leave their limits.
    pub(crate) fn master_options(&self, song: &str, options: Options) -> Result<Options> {
        let options = self.resolve_curve(options)?;
        if !options.valid() {
            return Err(message("stem_parameters"));
        }
        Ok(options.for_song(&self.song(song)?))
    }

    /// The masters of all quality levels of a song, not only of the active one.
    pub(crate) fn masters(&self, song: &str) -> Result<Vec<LevelMaster>> {
        let songs = self.settings()?.songs_dir;
        let con = self.lock();
        let mut stmt = con.prepare(&format!(
            "SELECT {SUMMARY},COALESCE(
                 (SELECT steps FROM song_renditions r
                      WHERE r.song_id=song_masters.song_id AND r.file=song_masters.source),
                 (SELECT json_extract(params,'$.inference_steps') FROM songs
                      WHERE songs.id=song_masters.song_id))
             FROM song_masters WHERE song_id=?1 ORDER BY created_at,rowid"
        ))?;
        let rows = stmt.query_map([song], |row| {
            let mut master: Master = crate::db::parse_json(row.get(0)?)?;
            master.locate(Path::new(&songs));
            Ok(LevelMaster {
                steps: row.get(1)?,
                master,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// The queued master `id`. Fails if it was cancelled or its stored options leave the limits,
    /// which a library written by another version or by hand could hold.
    pub(crate) fn master_job(&self, id: &str) -> Result<Job> {
        let (song, source, options, current): (String, String, String, Option<String>) = self
            .lock()
            .query_row(
                "SELECT song_id,source,options,file FROM song_masters
                 WHERE id=?1 AND status IN ('separating','rendering')",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?
            .ok_or(Error::Cancelled)?;
        let Recipe { options, effect } = serde_json::from_str(&options)?;
        if !options.valid() {
            return Err(message("stem_parameters"));
        }
        let songs = self.settings()?.songs_dir;
        let [first, second] = names(id);
        Ok(Job {
            file: if current.as_ref() == Some(&first) {
                second
            } else {
                first
            },
            song: self.song(&song)?,
            source: safe_song_path(Path::new(&songs), &source)?,
            options,
            effect,
        })
    }

    /// The effect of the last run for the active quality of a song.
    pub(crate) fn master_effect(&self, song: &str) -> Result<Option<Effect>> {
        let effect: Option<String> = self
            .lock()
            .query_row(
                "SELECT json_extract(options,'$.effect') FROM song_masters
                 WHERE (song_id,source)=(SELECT id,file FROM songs WHERE id=?1)",
                [song],
                |row| row.get(0),
            )
            .optional()?
            .flatten();
        Ok(effect.as_deref().map(serde_json::from_str).transpose()?)
    }

    /// The tracks are ready. Fails if the run was cancelled.
    pub(crate) fn render_master(&self, id: &str) -> Result<()> {
        let updated = self.lock().execute(
            "UPDATE song_masters SET status='rendering'
             WHERE id=?1 AND status IN ('separating','rendering')",
            [id],
        )?;
        if updated == 0 {
            return Err(Error::Cancelled);
        }
        Ok(())
    }

    /// Store a finished master and return the file it replaces. The song plays it from now on,
    /// unless it has moved on to another quality level in the meantime. Fails if the run was cancelled.
    pub(crate) fn finish_master(
        &self,
        id: &str,
        file: &str,
        outcome: &Outcome,
    ) -> Result<Option<String>> {
        let mut con = self.lock();
        let tx = con.transaction()?;
        let replaced = tx
            .query_row(
                "SELECT file FROM song_masters WHERE id=?1 AND status='rendering'",
                [id],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(Error::Cancelled)?;
        tx.execute(
            "UPDATE song_masters SET status='done',file=?2,result=?3,finished_at=?4 WHERE id=?1",
            params![id, file, serde_json::to_string(outcome)?, now()],
        )?;
        tx.execute(
            "UPDATE main.songs SET master_active=1
             WHERE (id,file)=(SELECT song_id,source FROM song_masters WHERE id=?1)",
            [id],
        )?;
        tx.commit()?;
        Ok(replaced)
    }

    pub(crate) fn fail_master(&self, id: &str, error: &Error) -> Result<()> {
        let (status, text) = match error {
            Error::Cancelled => ("cancelled", None),
            error => ("error", Some(error.to_string())),
        };
        self.lock().execute(
            "UPDATE song_masters SET status=?2,error=?3
             WHERE id=?1 AND status IN ('separating','rendering')",
            params![id, status, text],
        )?;
        Ok(())
    }

    pub(crate) fn cancel_master(&self, id: &str) -> Result<bool> {
        Ok(self.lock().execute(
            &format!(
                "UPDATE song_masters SET status='cancelled' WHERE id=?1 AND status IN {ACTIVE}"
            ),
            [id],
        )? == 1)
    }

    /// Go back to the original alone.
    pub(crate) fn remove_master(&self, song: &str, id: &str) -> Result<()> {
        let songs = self.settings()?.songs_dir;
        let file: Option<String> = self
            .lock()
            .query_row(
                &format!(
                    "DELETE FROM song_masters WHERE id=?1 AND song_id=?2
                     AND status NOT IN {ACTIVE} RETURNING file"
                ),
                [id, song],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| message("master_running"))?;
        for file in belongings(id, file) {
            remove_file(&safe_song_path(Path::new(&songs), &file)?)?;
        }
        Ok(())
    }

    /// Masters in the library, which are allowed to keep separated tracks.
    pub(crate) fn master_ids(&self) -> Result<HashSet<String>> {
        let con = self.lock();
        let mut stmt = con.prepare("SELECT id FROM song_masters")?;
        let ids = stmt.query_map([], |row| row.get(0))?;
        Ok(ids.collect::<rusqlite::Result<_>>()?)
    }

    /// Choose whether a song plays its master or its original.
    pub(crate) fn select_master(&self, song: &str, master: bool) -> Result<()> {
        self.lock().execute(
            "UPDATE main.songs SET master_active=?2 WHERE id=?1",
            params![song, master],
        )?;
        Ok(())
    }

    /// Forget the masters whose files did not come along when the library was copied or moved.
    pub(crate) fn keep_masters(&self, files: &[String]) -> Result<()> {
        self.lock().execute(
            "DELETE FROM song_masters
             WHERE file IS NOT NULL AND file NOT IN (SELECT value FROM json_each(?1))",
            [serde_json::to_string(files)?],
        )?;
        Ok(())
    }

    /// Existing files of all masters, for copying and moving the library.
    pub(crate) fn master_files(&self, root: &Path) -> Result<Vec<PathBuf>> {
        let con = self.lock();
        let mut stmt = con.prepare("SELECT file FROM song_masters WHERE file IS NOT NULL")?;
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

/// Delete a file that may already be gone.
pub(crate) fn remove_file(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

/// Whether the worker has or will get a master of this song.
pub(crate) fn is_pending(con: &Connection, song: &str) -> rusqlite::Result<bool> {
    con.query_row(
        &format!(
            "SELECT EXISTS(SELECT 1 FROM song_masters WHERE song_id=?1 AND status IN {ACTIVE})"
        ),
        [song],
        |row| row.get(0),
    )
}

/// Forget the masters of a deleted song. Returns the files that belonged to them.
pub(crate) fn remove(con: &Connection, song: &str) -> Result<Vec<String>> {
    let mut stmt = con.prepare("DELETE FROM song_masters WHERE song_id=?1 RETURNING id,file")?;
    let files = stmt
        .query_map([song], |row| {
            Ok(belongings(&row.get::<_, String>(0)?, row.get(1)?))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(files.into_iter().flatten().collect())
}
