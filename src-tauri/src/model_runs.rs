//! Remembers which models ran on this computer. The records stay in the local database;
//! only a report the user reads and opens can carry them elsewhere.

use crate::{
    catalog::Selection,
    db::Database,
    error::{Error, Result},
    hardware::{self, Hardware},
    state::AppState,
};
use rusqlite::{params, Row};
use serde_json::Value;
use std::time::Instant;

pub mod desktop;
mod report;
mod summary;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Outcome {
    Started,
    Completed,
    OutOfMemory,
    Timeout,
    Failed,
    Cancelled,
    Interrupted,
}

impl Outcome {
    const ALL: [Self; 7] = [
        Self::Started,
        Self::Completed,
        Self::OutOfMemory,
        Self::Timeout,
        Self::Failed,
        Self::Cancelled,
        Self::Interrupted,
    ];

    fn as_str(self) -> &'static str {
        match self {
            Self::Started => "started",
            Self::Completed => "completed",
            Self::OutOfMemory => "out_of_memory",
            Self::Timeout => "timeout",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Interrupted => "interrupted",
        }
    }

    fn parse(text: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|outcome| outcome.as_str() == text)
            .unwrap_or(Self::Failed)
    }

    fn of<T>(result: &Result<T>) -> Self {
        match result {
            Ok(_) => Self::Completed,
            Err(Error::OutOfMemory) => Self::OutOfMemory,
            Err(Error::EngineTimeout { .. }) => Self::Timeout,
            Err(Error::Cancelled) => Self::Cancelled,
            Err(Error::Message(code)) => Self::of_code(code),
            Err(_) => Self::Failed,
        }
    }

    /// Flash and the Labs engines report memory and time limits as translatable codes,
    /// such as `flash_out_of_memory` or `acemusic_cpp_timeout`.
    fn of_code(code: &str) -> Self {
        if code.ends_with("_out_of_memory") {
            Self::OutOfMemory
        } else if code.ends_with("_timeout") {
            Self::Timeout
        } else {
            Self::Failed
        }
    }
}

/// One stored attempt. It deliberately has no field for prompts, lyrics, titles or paths.
#[derive(Clone, Debug)]
struct ModelRun {
    selection: Selection,
    app_version: String,
    duration_seconds: Option<f64>,
    steps: Option<u32>,
    lora: bool,
    outcome: Outcome,
    backend: Option<String>,
    phase: Option<String>,
    render_seconds: Option<f64>,
}

impl ModelRun {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            selection: Selection {
                provider: row.get("provider")?,
                synthesis: row.get("synthesis")?,
                language: row.get("language")?,
            },
            app_version: row.get("app_version")?,
            duration_seconds: row.get("duration_seconds")?,
            steps: row.get("steps")?,
            lora: row.get("lora")?,
            outcome: Outcome::parse(&row.get::<_, String>("outcome")?),
            backend: row.get("backend")?,
            phase: row.get("phase")?,
            render_seconds: row.get("render_seconds")?,
        })
    }
}

/// An attempt in progress. It is stored before the engine starts, so a crash stays visible.
pub(crate) struct Recording {
    id: Option<i64>,
    started: Instant,
}

impl Recording {
    /// A failed write only costs the record and never stops the song.
    /// `seconds` is the length of one engine render.
    pub fn start(
        db: &Database,
        selection: &Selection,
        params: &Value,
        seconds: Option<f64>,
    ) -> Self {
        let id = db
            .start_model_run(selection, params, seconds, hardware::inspect())
            .inspect_err(|error| tracing::warn!(%error, "Could not record the model run"))
            .ok();
        Self {
            id,
            started: Instant::now(),
        }
    }

    /// Store how the engine ended. A shutdown leaves the attempt open for `recover`.
    pub fn finish(self, state: &AppState, result: &Result<(Vec<u8>, String, Value)>) {
        let Some(id) = self.id.filter(|_| !state.runtime.is_shutdown()) else {
            return;
        };
        let phase = state
            .runtime
            .progress()
            .filter(|_| result.is_err())
            .map(|job| job.progress.phase);
        let stored = state.db.finish_model_run(
            id,
            Outcome::of(result),
            backend(state, result).as_deref(),
            phase,
            self.started.elapsed().as_secs_f64(),
        );
        if let Err(error) = stored {
            tracing::warn!(%error, "Could not finish the model run record");
        }
    }
}

/// Native engines name their backend in the result; ACE-Step reports it while it is running.
fn backend(state: &AppState, result: &Result<(Vec<u8>, String, Value)>) -> Option<String> {
    use crate::engine::backend_status::Backend;
    if let Ok((_, _, meta)) = result {
        if let Some(name) = meta["backend"].as_str() {
            return Some(name.to_owned());
        }
    }
    let observed = state.backend_status().synthesis.backend;
    (observed != Backend::Unknown)
        .then(|| {
            serde_json::to_value(observed)
                .ok()?
                .as_str()
                .map(str::to_owned)
        })
        .flatten()
}

/// Attempts that were open when the app last ended never reached a result.
pub(crate) fn recover(db: &Database) -> Result<()> {
    db.lock().execute(
        "UPDATE model_runs SET outcome='interrupted' WHERE outcome='started'",
        [],
    )?;
    Ok(())
}

impl Database {
    fn start_model_run(
        &self,
        selection: &Selection,
        params: &Value,
        seconds: Option<f64>,
        hardware: &Hardware,
    ) -> Result<i64> {
        let con = self.lock();
        con.execute(
            "INSERT INTO model_runs (provider,synthesis,language,app_version,gpu,ram_bytes,duration_seconds,steps,lora,outcome)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,'started')",
            params![
                selection.provider,
                selection.synthesis,
                selection.language,
                crate::updates::installed_version(),
                hardware.gpu,
                hardware.ram_bytes as i64,
                seconds,
                params["inference_steps"].as_u64().map(|steps| steps as i64),
                !params["lora"].is_null(),
            ],
        )?;
        Ok(con.last_insert_rowid())
    }

    fn finish_model_run(
        &self,
        id: i64,
        outcome: Outcome,
        backend: Option<&str>,
        phase: Option<&str>,
        render_seconds: f64,
    ) -> Result<()> {
        self.lock().execute(
            "UPDATE model_runs SET outcome=?2,backend=?3,phase=?4,render_seconds=?5 WHERE id=?1",
            params![id, outcome.as_str(), backend, phase, render_seconds],
        )?;
        Ok(())
    }

    /// Finished attempts on the same graphics card and whole GiB of RAM, oldest first.
    fn model_runs(&self, hardware: &Hardware) -> Result<Vec<ModelRun>> {
        let con = self.lock();
        let mut statement = con.prepare(
            "SELECT * FROM model_runs WHERE outcome<>'started' AND gpu=?1 AND ram_bytes>>30=?2 ORDER BY id",
        )?;
        let runs = statement
            .query_map(
                params![hardware.gpu, (hardware.ram_bytes >> 30) as i64],
                ModelRun::read,
            )?
            .collect::<rusqlite::Result<_>>()?;
        Ok(runs)
    }
}
