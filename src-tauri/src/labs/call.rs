//! One start of a Labs engine as a process that the app supervises and can end at any time.
use super::LabsEngine;
use crate::{
    engine::process::OwnedProcess,
    error::{Error, Result},
};
use std::{
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant},
};
use tokio::io::AsyncReadExt;
use tokio_util::sync::CancellationToken;

const POLL: Duration = Duration::from_millis(200);

/// Whether the engine may still start. Asked last, because switch and license can change until then.
pub type Permission<'a> = &'a (dyn Fn() -> Result<()> + Sync);

/// A song or a check of the graphics card.
pub(super) struct Call<'a> {
    pub engine: LabsEngine,
    pub executable: &'a Path,
    pub data_root: &'a Path,
    pub timeout: Duration,
    pub permission: Permission<'a>,
}

impl Call<'_> {
    /// Collects the messages of every start.
    pub fn log(&self) -> PathBuf {
        let name = format!("logs/{}.log", self.engine.file_name());
        self.data_root.join(name)
    }

    /// Prepare everything, ask for permission and start. Then wait for the engine, report each second and
    /// return its exit code. Returning early drops the process, which ends it.
    pub async fn run(
        &self,
        arguments: &[String],
        cancel: &CancellationToken,
        configure: impl FnOnce(&mut Command),
        mut elapsed: impl FnMut(u64),
    ) -> Result<Option<i32>> {
        tokio::fs::create_dir_all(self.data_root.join("logs")).await?;
        let environment = crate::hardware::vulkan_environment();
        (self.permission)()?;
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let mut process =
            OwnedProcess::spawn_configured(self.executable, arguments, &self.log(), |command| {
                command.envs(environment.iter().cloned());
                configure(command);
            })?;
        let started = Instant::now();
        let mut reported = None;
        loop {
            if let Some(status) = process.status()? {
                return Ok(status.code());
            }
            if started.elapsed() >= self.timeout {
                return Err(self.engine.error("timeout"));
            }
            let seconds = started.elapsed().as_secs();
            if reported.replace(seconds) != Some(seconds) {
                elapsed(seconds);
            }
            tokio::select! {
                _ = cancel.cancelled() => return Err(Error::Cancelled),
                _ = tokio::time::sleep(POLL) => {}
            }
        }
    }
}

/// Read a file unless it is longer than allowed. A faulty engine must not fill the memory of the app.
pub(super) async fn read_within(file: &Path, limit: u64) -> std::io::Result<Option<Vec<u8>>> {
    let mut content = Vec::new();
    let file = tokio::fs::File::open(file).await?;
    let length = file.take(limit + 1).read_to_end(&mut content).await?;
    Ok((length as u64 <= limit).then_some(content))
}
