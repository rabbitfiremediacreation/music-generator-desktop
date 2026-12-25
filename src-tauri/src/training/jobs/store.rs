//! Trainings in the library database.
use super::{Job, Phase, Status};
use crate::{
    db::{parse_json, Database},
    error::{message, Result},
    training::{
        comparison::samples,
        options::Options,
        store::{found, loaded, stored},
        trainer,
    },
    types::{id, now},
};
use rusqlite::{params, Connection, OptionalExtension, Row};
use std::collections::HashMap;

const FIELDS: &str = "id,dataset_id,trainer,options,status,phase,completed,total,error,error_clip,
    seconds,peak_memory_bytes,created_at,finished_at";
const MISSING: &str = "training_job_missing";

/// How a run ended.
pub(super) struct Ending {
    pub status: Status,
    pub error: Option<String>,
    pub error_clip: Option<String>,
    pub seconds: f64,
    pub peak_memory_bytes: Option<u64>,
}

impl Database {
    /// All trainings of a dataset, newest first.
    pub(super) fn training_jobs(&self, dataset: &str) -> Result<Vec<Job>> {
        let con = self.lock();
        let mut query = con.prepare(&format!(
            "SELECT {FIELDS} FROM training_jobs WHERE dataset_id=?1 ORDER BY rowid DESC"
        ))?;
        let jobs = query.query_map([dataset], |row| job(&con, row))?;
        Ok(jobs.collect::<rusqlite::Result<_>>()?)
    }

    pub(in crate::training) fn training_job(&self, id: &str) -> Result<Job> {
        let con = self.lock();
        con.query_row(
            &format!("SELECT {FIELDS} FROM training_jobs WHERE id=?1"),
            [id],
            |row| job(&con, row),
        )
        .optional()?
        .ok_or_else(|| message(MISSING))
    }

    /// The training, if it is neither waiting nor running and still has its clips.
    pub(super) fn idle_training_job(&self, id: &str) -> Result<Job> {
        let job = self.training_job(id)?;
        if !matches!(job.status, Status::Stopped | Status::Failed) {
            return Err(message("training_not_stopped"));
        }
        Ok(job)
    }

    pub(super) fn training_job_states(&self) -> Result<HashMap<String, Status>> {
        let con = self.lock();
        let mut query = con.prepare("SELECT id,status FROM training_jobs")?;
        let states = query.query_map([], |row| Ok((row.get(0)?, loaded(row.get(1)?)?)))?;
        Ok(states.collect::<rusqlite::Result<_>>()?)
    }

    pub(super) fn is_training(&self) -> Result<bool> {
        Ok(self.lock().query_row(
            "SELECT EXISTS(SELECT 1 FROM training_jobs WHERE status IN ('running','stopping'))",
            [],
            |row| row.get(0),
        )?)
    }

    pub(super) fn add_training_job(
        &self,
        dataset: &str,
        trainer: &str,
        options: &Options,
    ) -> Result<String> {
        let (id, now) = (id(), now());
        self.lock().execute(
            "INSERT INTO training_jobs(id,dataset_id,trainer,options,status,created_at,queued_at)
             VALUES(?1,?2,?3,?4,'queued',?5,?5)",
            params![id, dataset, trainer, serde_json::to_string(options)?, now],
        )?;
        Ok(id)
    }

    pub(super) fn queue_training_job(&self, id: &str) -> Result<()> {
        let queued = self.lock().execute(
            "UPDATE training_jobs SET status='queued',phase=NULL,completed=0,total=0,error=NULL,
             error_clip=NULL,finished_at=NULL,queued_at=?2
             WHERE id=?1 AND status IN ('stopped','failed')",
            params![id, now()],
        )?;
        found(queued, "training_not_stopped")
    }

    /// Forget everything the runs so far have reached.
    pub(super) fn reset_training_job(&self, id: &str) -> Result<()> {
        let mut con = self.lock();
        let tx = con.transaction()?;
        tx.execute("DELETE FROM training_checkpoints WHERE job_id=?1", [id])?;
        tx.execute("DELETE FROM training_losses WHERE job_id=?1", [id])?;
        tx.execute("DELETE FROM training_held_out WHERE job_id=?1", [id])?;
        tx.execute(
            "UPDATE training_jobs SET seconds=0,peak_memory_bytes=NULL WHERE id=?1",
            [id],
        )?;
        Ok(tx.commit()?)
    }

    /// Whether there was anything to stop.
    pub(super) fn stop_training_job(&self, id: &str) -> Result<bool> {
        let stopped = self.lock().execute(
            "UPDATE training_jobs SET status=iif(status='queued','stopped','stopping')
             WHERE id=?1 AND status IN ('queued','running')",
            [id],
        )?;
        Ok(stopped == 1)
    }

    pub(super) fn stop_all_trainings(&self) -> Result<()> {
        self.lock().execute(
            "UPDATE training_jobs SET status='stopped'
             WHERE status IN ('queued','running','stopping')",
            [],
        )?;
        Ok(())
    }

    /// Forget a training, unless it is running. Gives the samples of its comparison.
    pub(super) fn delete_training_job(&self, id: &str) -> Result<Vec<String>> {
        let con = self.lock();
        let samples = rows(
            &con,
            "SELECT id FROM training_samples WHERE job_id=?1",
            id,
            |row| row.get(0),
        )?;
        let deleted = con.execute(
            "DELETE FROM training_jobs WHERE id=?1 AND status NOT IN ('running','stopping')",
            [id],
        )?;
        found(deleted, "training_running")?;
        Ok(samples)
    }

    pub(super) fn note_training_progress(
        &self,
        id: &str,
        phase: Phase,
        completed: u32,
        total: u32,
    ) -> Result<()> {
        self.lock().execute(
            "UPDATE training_jobs SET phase=?2,completed=?3,total=?4 WHERE id=?1",
            params![id, stored(phase)?, completed, total],
        )?;
        Ok(())
    }

    /// A continued training repeats the steps after its checkpoint and replaces their values.
    pub(super) fn add_training_loss(&self, id: &str, step: u32, loss: f64) -> Result<()> {
        self.lock().execute(
            "INSERT OR REPLACE INTO training_losses(job_id,step,loss) VALUES(?1,?2,?3)",
            params![id, step, loss],
        )?;
        Ok(())
    }

    /// A continued training measures the same again.
    pub(super) fn add_training_held_out(&self, id: &str, step: u32, loss: f64) -> Result<()> {
        self.lock().execute(
            "INSERT OR REPLACE INTO training_held_out(job_id,step,loss) VALUES(?1,?2,?3)",
            params![id, step, loss],
        )?;
        Ok(())
    }

    pub(super) fn add_training_checkpoint(&self, id: &str, step: u32, folder: &str) -> Result<()> {
        self.lock().execute(
            "INSERT OR REPLACE INTO training_checkpoints(job_id,step,folder) VALUES(?1,?2,?3)",
            params![id, step, folder],
        )?;
        Ok(())
    }

    /// The folder of a checkpoint, relative to all checkpoints of the training.
    pub(super) fn training_checkpoint(&self, id: &str, step: u32) -> Result<String> {
        self.lock()
            .query_row(
                "SELECT folder FROM training_checkpoints WHERE job_id=?1 AND step=?2",
                params![id, step],
                |row| row.get(0),
            )
            .optional()?
            .ok_or_else(|| message("training_adapter_missing"))
    }

    pub(super) fn finish_training_job(&self, id: &str, ending: &Ending) -> Result<()> {
        self.lock().execute(
            "UPDATE training_jobs SET status=?2,error=?3,error_clip=?4,seconds=seconds+?5,
             peak_memory_bytes=COALESCE(MAX(?6,COALESCE(peak_memory_bytes,0)),peak_memory_bytes),
             finished_at=?7 WHERE id=?1",
            params![
                id,
                stored(ending.status)?,
                ending.error,
                ending.error_clip,
                ending.seconds,
                ending.peak_memory_bytes,
                now(),
            ],
        )?;
        Ok(())
    }

    /// Name a clip by its recording and, unless it begins with it, its position there.
    pub(super) fn training_clip_name(&self, clip: &str) -> Result<Option<String>> {
        let found = self
            .lock()
            .query_row(
                "SELECT r.name,c.start_second FROM training_clips c
                 JOIN training_recordings r ON r.id=c.recording_id WHERE c.id=?1",
                [clip],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, f64>(1)? as u64)),
            )
            .optional()?;
        Ok(found.map(|(name, start)| match start {
            0 => name,
            _ => format!("{name} · {}:{:02}", start / 60, start % 60),
        }))
    }
}

fn job(con: &Connection, row: &Row<'_>) -> rusqlite::Result<Job> {
    let id: String = row.get(0)?;
    let trainer: String = row.get(2)?;
    let known = trainer::find(&trainer).ok();
    let phase: Option<String> = row.get(5)?;
    Ok(Job {
        checkpoints: rows(
            con,
            "SELECT step FROM training_checkpoints WHERE job_id=?1 ORDER BY step",
            &id,
            |row| row.get(0),
        )?,
        losses: rows(
            con,
            "SELECT step,loss FROM training_losses WHERE job_id=?1 ORDER BY step",
            &id,
            point,
        )?,
        held_out: rows(
            con,
            "SELECT step,loss FROM training_held_out WHERE job_id=?1 ORDER BY step",
            &id,
            point,
        )?,
        samples: samples(con, &id)?,
        id,
        dataset_id: row.get(1)?,
        trainer_name: known.map_or(&*trainer, |known| known.name).into(),
        license: known.map(|known| known.license),
        trainer,
        options: parse_json(row.get(3)?)?,
        status: loaded(row.get(4)?)?,
        phase: phase.map(loaded).transpose()?,
        completed: row.get(6)?,
        total: row.get(7)?,
        error: row.get(8)?,
        error_clip: row.get(9)?,
        seconds: row.get(10)?,
        peak_memory_bytes: row.get(11)?,
        created_at: row.get(12)?,
        finished_at: row.get(13)?,
    })
}

fn point(row: &Row<'_>) -> rusqlite::Result<(u32, f64)> {
    Ok((row.get(0)?, row.get(1)?))
}

fn rows<T>(
    con: &Connection,
    query: &str,
    job: &str,
    read: impl FnMut(&Row<'_>) -> rusqlite::Result<T>,
) -> rusqlite::Result<Vec<T>> {
    con.prepare_cached(query)?.query_map([job], read)?.collect()
}
