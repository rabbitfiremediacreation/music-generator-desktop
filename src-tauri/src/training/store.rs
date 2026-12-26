//! Datasets in the library database.
use super::{
    dataset::{
        Clip, ClipChange, Dataset, DatasetChange, Recording, RecordingChange, Split, Summary,
    },
    import::Known,
    measure::Measured,
    origin::Origin,
    readiness,
    sections::sections,
};
use crate::{
    db::{parse_json, Database},
    error::{message, Result},
    types::{id, now},
};
use rusqlite::{params, Connection, OptionalExtension, Row, TransactionBehavior};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::Value;
use std::collections::HashSet;

const LONGEST_NAME: usize = 120;
const LONGEST_TRIGGER: usize = 60;
const LONGEST_TEXT: usize = 20_000;
const FASTEST_BPM: u32 = 300;
/// One of this many recordings stays out of the training for the listening test.
const HELD_OUT_SHARE: usize = 5;

/// What a deleted dataset leaves behind on the disk.
pub(super) struct Unused {
    pub recordings: Vec<String>,
    pub jobs: Vec<String>,
    /// Parts of listening comparisons, which may still be waiting.
    pub samples: Vec<String>,
}

impl Database {
    pub(super) fn training_datasets(&self) -> Result<Vec<Summary>> {
        let ids = {
            let con = self.lock();
            let mut query = con.prepare("SELECT id FROM training_datasets ORDER BY rowid DESC")?;
            let ids = query.query_map([], |row| row.get::<_, String>(0))?;
            ids.collect::<rusqlite::Result<Vec<_>>>()?
        };
        ids.iter()
            .map(|id| Ok(self.training_dataset(id)?.summary()))
            .collect()
    }

    /// One dataset with everything in it and with what is still missing.
    pub fn training_dataset(&self, dataset: &str) -> Result<Dataset> {
        let con = self.lock();
        let (name, trigger_word) = con
            .query_row(
                "SELECT name,trigger_word FROM training_datasets WHERE id=?1",
                [dataset],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| message("training_dataset_missing"))?;
        let mut query = con.prepare(
            "SELECT id,name,seconds,usage_right,split,language,bpm,musical_key,origin
             FROM training_recordings WHERE dataset_id=?1 ORDER BY rowid",
        )?;
        let recordings = query
            .query_map([dataset], |row| recording(&con, row))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Dataset::new(dataset.into(), name, trigger_word, recordings))
    }

    pub(super) fn create_training_dataset(&self, name: &str) -> Result<String> {
        let (id, name) = (id(), line(name, LONGEST_NAME)?);
        if name.is_empty() {
            return Err(message("training_name"));
        }
        self.lock().execute(
            "INSERT INTO training_datasets(id,name,created_at) VALUES(?1,?2,?3)",
            params![id, name, now()],
        )?;
        Ok(id)
    }

    pub(super) fn update_training_dataset(&self, id: &str, change: &DatasetChange) -> Result<()> {
        let changed = self.lock().execute(
            "UPDATE training_datasets SET name=COALESCE(?2,name),
             trigger_word=COALESCE(?3,trigger_word) WHERE id=?1",
            params![
                id,
                name(&change.name)?,
                optional_line(&change.trigger_word, LONGEST_TRIGGER)?
            ],
        )?;
        found(changed, "training_dataset_missing")
    }

    /// Forget a dataset with its trainings, unless one of them is running.
    pub(super) fn delete_training_dataset(&self, id: &str) -> Result<Unused> {
        let mut con = self.lock();
        let tx = con.transaction()?;
        let running: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM training_jobs
             WHERE dataset_id=?1 AND status IN ('running','stopping'))",
            [id],
            |row| row.get(0),
        )?;
        if running {
            return Err(message("training_running"));
        }
        let ids = |query: &str| -> rusqlite::Result<_> {
            tx.prepare(query)?
                .query_map([id], |row| row.get(0))?
                .collect()
        };
        let unused = Unused {
            recordings: ids("SELECT id FROM training_recordings WHERE dataset_id=?1")?,
            jobs: ids("SELECT id FROM training_jobs WHERE dataset_id=?1")?,
            samples: ids("SELECT s.id FROM training_samples s
                 JOIN training_jobs j ON j.id=s.job_id WHERE j.dataset_id=?1")?,
        };
        let deleted = tx.execute("DELETE FROM training_datasets WHERE id=?1", [id])?;
        found(deleted, "training_dataset_missing")?;
        tx.commit()?;
        Ok(unused)
    }

    pub(super) fn training_recording_ids(&self) -> Result<HashSet<String>> {
        let con = self.lock();
        let mut query = con.prepare("SELECT id FROM training_recordings")?;
        let ids = query.query_map([], |row| row.get(0))?;
        Ok(ids.collect::<rusqlite::Result<_>>()?)
    }

    /// Add a recording with one clip that covers all of it, and propose its side of the split.
    pub(super) fn add_training_recording(
        &self,
        dataset: &str,
        recording: &str,
        known: &Known,
        measured: &Measured,
    ) -> Result<()> {
        let mut con = self.lock();
        let tx = con.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let exists: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM training_datasets WHERE id=?1)",
            [dataset],
            |row| row.get(0),
        )?;
        found(exists.into(), "training_dataset_missing")?;
        let added = tx.execute(
            "INSERT INTO training_recordings
             (id,dataset_id,audio_hash,name,seconds,peaks,split,language,bpm,musical_key,origin)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)
             ON CONFLICT(dataset_id,audio_hash) DO NOTHING",
            params![
                recording,
                dataset,
                measured.hash,
                shortened(&known.name),
                measured.seconds,
                serde_json::to_string(&measured.peaks)?,
                stored(proposed_split(&tx, dataset)?)?,
                known.language,
                known.bpm,
                known.key,
                known
                    .origin
                    .as_ref()
                    .map(serde_json::to_string)
                    .transpose()?,
            ],
        )?;
        found(added, "training_duplicate")?;
        let (caption, lyrics) = (known.caption.trim(), known.lyrics.trim());
        insert_clip(&tx, recording, (0.0, measured.seconds), caption, lyrics)?;
        Ok(tx.commit()?)
    }

    pub(super) fn update_training_recording(
        &self,
        id: &str,
        change: &RecordingChange,
    ) -> Result<()> {
        if change.bpm.is_some_and(|bpm| bpm > FASTEST_BPM) {
            return Err(message("training_tempo_range"));
        }
        let changed = self.lock().execute(
            "UPDATE training_recordings SET name=COALESCE(?2,name),
             usage_right=COALESCE(?3,usage_right),split=COALESCE(?4,split),
             language=COALESCE(?5,language),bpm=COALESCE(?6,bpm),
             musical_key=COALESCE(?7,musical_key) WHERE id=?1",
            params![
                id,
                name(&change.name)?,
                change.usage_right.map(stored).transpose()?,
                change.split.map(stored).transpose()?,
                optional_line(&change.language, LONGEST_TRIGGER)?,
                change.bpm,
                optional_line(&change.key, LONGEST_TRIGGER)?,
            ],
        )?;
        found(changed, "training_recording_missing")
    }

    pub(super) fn remove_training_recording(&self, id: &str) -> Result<()> {
        let removed = self
            .lock()
            .execute("DELETE FROM training_recordings WHERE id=?1", [id])?;
        found(removed, "training_recording_missing")
    }

    pub(super) fn training_peaks(&self, id: &str) -> Result<Vec<f32>> {
        self.lock()
            .query_row(
                "SELECT peaks FROM training_recordings WHERE id=?1",
                [id],
                |row| parse_json(row.get(0)?),
            )
            .optional()?
            .ok_or_else(|| message("training_recording_missing"))
    }

    /// Add another clip over the whole recording, which the user then narrows down.
    pub(super) fn add_training_clip(&self, recording: &str) -> Result<()> {
        let con = self.lock();
        let seconds = con
            .query_row(
                "SELECT seconds FROM training_recordings WHERE id=?1",
                [recording],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| message("training_recording_missing"))?;
        insert_clip(&con, recording, (0.0, seconds), "", "")
    }

    /// Only the borders of the recording limit a clip here. Its length is a matter of readiness,
    /// so start and end can be moved one after the other.
    pub(super) fn update_training_clip(&self, id: &str, change: &ClipChange) -> Result<()> {
        let con = self.lock();
        let seconds: f64 = con
            .query_row(
                "SELECT r.seconds FROM training_clips c
                 JOIN training_recordings r ON r.id=c.recording_id WHERE c.id=?1",
                [id],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| message("training_clip_missing"))?;
        let mut borders = change.start.iter().chain(&change.end);
        if !borders.all(|second| (0.0..=seconds).contains(second)) {
            return Err(message("training_range"));
        }
        con.execute(
            "UPDATE training_clips SET start_second=COALESCE(?2,start_second),
             end_second=COALESCE(?3,end_second),caption=COALESCE(?4,caption),
             lyrics=COALESCE(?5,lyrics) WHERE id=?1",
            params![
                id,
                change.start,
                change.end,
                text(&change.caption)?,
                text(&change.lyrics)?
            ],
        )?;
        Ok(())
    }

    /// Remove a clip, but never the last one of its recording.
    pub(super) fn remove_training_clip(&self, id: &str) -> Result<()> {
        let removed = self.lock().execute(
            "DELETE FROM training_clips WHERE id=?1 AND EXISTS(SELECT 1 FROM training_clips other
             WHERE other.recording_id=training_clips.recording_id AND other.id<>training_clips.id)",
            [id],
        )?;
        found(removed, "training_last_clip")
    }

    /// Replace a clip by sections that share its caption. Lyrics belong to the whole clip and
    /// cannot be divided, so the sections start without them.
    pub(super) fn split_training_clip(&self, clip: &str, seconds: f64) -> Result<()> {
        let mut con = self.lock();
        let tx = con.transaction()?;
        let (recording, start, end, caption): (String, f64, f64, String) = tx
            .query_row(
                "SELECT recording_id,start_second,end_second,caption
                 FROM training_clips WHERE id=?1",
                [clip],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .optional()?
            .ok_or_else(|| message("training_clip_missing"))?;
        let sections = sections(start, end, seconds)?;
        if sections.len() == 1 {
            return Ok(());
        }
        tx.execute("DELETE FROM training_clips WHERE id=?1", [clip])?;
        for range in sections {
            insert_clip(&tx, &recording, range, &caption, "")?;
        }
        Ok(tx.commit()?)
    }
}

/// Hold a new recording out as long as fewer than a fifth are. That makes every fifth one a test
/// recording, keeps earlier choices and works again after the test recordings were removed.
fn proposed_split(con: &Connection, dataset: &str) -> rusqlite::Result<Split> {
    let (recordings, held_out): (usize, usize) = con.query_row(
        "SELECT COUNT(*),COUNT(*) FILTER (WHERE split='held_out')
         FROM training_recordings WHERE dataset_id=?1",
        [dataset],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    Ok(if held_out < (recordings + 1) / HELD_OUT_SHARE {
        Split::HeldOut
    } else {
        Split::Train
    })
}

fn insert_clip(
    con: &Connection,
    recording: &str,
    (start, end): (f64, f64),
    caption: &str,
    lyrics: &str,
) -> Result<()> {
    con.execute(
        "INSERT INTO training_clips(id,recording_id,start_second,end_second,caption,lyrics)
         VALUES(?1,?2,?3,?4,?5,?6)",
        params![id(), recording, start, end, caption, lyrics],
    )?;
    Ok(())
}

fn recording(con: &Connection, row: &Row<'_>) -> rusqlite::Result<Recording> {
    let id: String = row.get(0)?;
    let usage_right = row.get::<_, Option<String>>(3)?.map(loaded).transpose()?;
    let origin: Option<String> = row.get(8)?;
    let origin: Option<Origin> = origin.map(parse_json).transpose()?;
    Ok(Recording {
        clips: clips(con, &id)?,
        id,
        name: row.get(1)?,
        seconds: row.get(2)?,
        usage_right,
        split: loaded(row.get(4)?)?,
        language: row.get(5)?,
        bpm: row.get(6)?,
        key: row.get(7)?,
        trains_only: origin.as_ref().and_then(Origin::trains_only),
        origin,
        issues: readiness::recording(usage_right),
    })
}

fn clips(con: &Connection, recording: &str) -> rusqlite::Result<Vec<Clip>> {
    let mut query = con.prepare_cached(
        "SELECT id,start_second,end_second,caption,lyrics FROM training_clips
         WHERE recording_id=?1 ORDER BY start_second,rowid",
    )?;
    let rows = query.query_map([recording], |row| {
        let (start, end, caption) = (row.get(1)?, row.get(2)?, row.get::<_, String>(3)?);
        Ok(Clip {
            id: row.get(0)?,
            start,
            end,
            issues: readiness::clip(start, end, &caption),
            caption,
            lyrics: row.get(4)?,
        })
    })?;
    rows.collect()
}

/// The name an enum value has in the database, which is the one the interface uses.
pub(super) fn stored(value: impl Serialize) -> Result<String> {
    Ok(serde_json::from_value(serde_json::to_value(value)?)?)
}

pub(super) fn loaded<T: DeserializeOwned>(name: String) -> rusqlite::Result<T> {
    parse_json(Value::String(name).to_string())
}

/// Report `error` if a statement concerned no row.
pub(super) fn found(rows: usize, error: &str) -> Result<()> {
    if rows == 0 {
        return Err(message(error));
    }
    Ok(())
}

fn name(value: &Option<String>) -> Result<Option<&str>> {
    let name = optional_line(value, LONGEST_NAME)?;
    if name == Some("") {
        return Err(message("training_name"));
    }
    Ok(name)
}

fn optional_line(value: &Option<String>, longest: usize) -> Result<Option<&str>> {
    value.as_deref().map(|text| line(text, longest)).transpose()
}

/// `text` without surrounding spaces, if it is a single line of at most `longest` characters.
fn line(text: &str, longest: usize) -> Result<&str> {
    let text = text.trim();
    if text.chars().count() > longest || text.contains(char::is_control) {
        return Err(message("training_text_length"));
    }
    Ok(text)
}

fn text(value: &Option<String>) -> Result<Option<&str>> {
    let text = value.as_deref().map(str::trim);
    if text.is_some_and(|text| text.chars().count() > LONGEST_TEXT) {
        return Err(message("training_text_length"));
    }
    Ok(text)
}

/// The name of a file or song, cut to the length a name may have.
fn shortened(name: &str) -> String {
    let words = name.split_whitespace().collect::<Vec<_>>().join(" ");
    words.chars().take(LONGEST_NAME).collect()
}
