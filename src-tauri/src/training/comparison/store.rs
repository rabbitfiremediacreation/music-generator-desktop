//! Listening comparisons in the library database.
use super::{Draft, Sample};
use crate::{
    db::{parse_json, Database},
    error::{message, Result},
    training::store::{loaded, stored},
    types::now,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::Value;
use std::collections::HashSet;

/// The comparison of a training, in the order its samples are made.
pub(in crate::training) fn samples(con: &Connection, job: &str) -> rusqlite::Result<Vec<Sample>> {
    let mut query = con.prepare_cached(
        "SELECT id,prompt,step,json_extract(params,'$.lora.scale'),
             json_extract(params,'$.caption'),status,error
         FROM training_samples WHERE job_id=?1 ORDER BY rowid",
    )?;
    let samples = query.query_map([job], |row| {
        Ok(Sample {
            id: row.get(0)?,
            prompt: loaded(row.get(1)?)?,
            step: row.get(2)?,
            strength: row.get(3)?,
            caption: row.get(4)?,
            status: row.get(5)?,
            error: row.get(6)?,
        })
    })?;
    samples.collect()
}

impl Database {
    /// Queue a new comparison and forget the old one. Gives the samples it had.
    pub(super) fn replace_samples(&self, job: &str, drafts: &[Draft]) -> Result<Vec<String>> {
        let mut con = self.lock();
        let tx = con.transaction()?;
        let replaced = remove(&tx, job)?;
        for draft in drafts {
            tx.execute(
                "INSERT INTO training_samples(id,job_id,prompt,step,adapter,params,status,created_at)
                 VALUES(?1,?2,?3,?4,?5,?6,'queued',?7)",
                params![
                    draft.id,
                    job,
                    stored(draft.prompt)?,
                    draft.step,
                    draft.adapter,
                    draft.params.to_string(),
                    now(),
                ],
            )?;
        }
        tx.commit()?;
        Ok(replaced)
    }

    pub(in crate::training) fn delete_samples(&self, job: &str) -> Result<Vec<String>> {
        Ok(remove(&self.lock(), job)?)
    }

    /// The training and the parameters of a sample that is being made.
    pub(crate) fn running_sample(&self, id: &str) -> Result<(String, Value)> {
        self.lock()
            .query_row(
                "SELECT job_id,params FROM training_samples WHERE id=?1 AND status='running'",
                [id],
                |row| Ok((row.get(0)?, parse_json(row.get(1)?)?)),
            )
            .optional()?
            .ok_or(crate::error::Error::Cancelled)
    }

    /// Whether the sample still existed and nobody had stopped it.
    pub(crate) fn finish_sample(&self, id: &str, file: &str) -> Result<bool> {
        let finished = self.lock().execute(
            "UPDATE training_samples SET status='done',file=?2 WHERE id=?1 AND status='running'",
            params![id, file],
        )?;
        Ok(finished == 1)
    }

    pub(crate) fn fail_sample(&self, id: &str, error: &str) -> Result<()> {
        self.lock().execute(
            "UPDATE training_samples SET status='error',error=?2 WHERE id=?1 AND status='running'",
            params![id, error],
        )?;
        Ok(())
    }

    /// Whether there was anything to stop.
    pub(super) fn cancel_sample(&self, id: &str) -> Result<bool> {
        let cancelled = self.lock().execute(
            "UPDATE training_samples SET status='cancelled'
             WHERE id=?1 AND status IN ('queued','running')",
            [id],
        )?;
        Ok(cancelled == 1)
    }

    pub(super) fn requeue_samples(&self) -> Result<()> {
        self.lock().execute(
            "UPDATE training_samples SET status='queued' WHERE status='running'",
            [],
        )?;
        Ok(())
    }

    /// The adapters of all comparisons that are not finished yet.
    pub(super) fn needed_candidates(&self) -> Result<HashSet<String>> {
        let con = self.lock();
        let mut query = con.prepare(
            "SELECT DISTINCT adapter FROM training_samples WHERE adapter IS NOT NULL AND job_id IN
                 (SELECT job_id FROM training_samples WHERE status IN ('queued','running'))",
        )?;
        let adapters = query.query_map([], |row| row.get(0))?;
        Ok(adapters.collect::<rusqlite::Result<_>>()?)
    }

    /// The training and the file name of a finished sample.
    pub(in crate::training) fn sample_file(&self, id: &str) -> Result<(String, String)> {
        self.lock()
            .query_row(
                "SELECT job_id,file FROM training_samples WHERE id=?1 AND status='done'",
                [id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?
            .ok_or_else(|| message("training_audio_missing"))
    }
}

fn remove(con: &Connection, job: &str) -> rusqlite::Result<Vec<String>> {
    con.prepare("DELETE FROM training_samples WHERE job_id=?1 RETURNING id")?
        .query_map([job], |row| row.get(0))?
        .collect()
}
