use crate::{
    engine::process::OwnedProcess,
    error::{message, Error, Result},
};
use std::{
    path::Path,
    time::{Duration, Instant},
};
use tokio::io::AsyncReadExt;
use tokio_util::sync::CancellationToken;

const LOG: &str = "flash-vulkan.log";
/// Lets the engine use faster Vulkan features that distort lyrics. The app never passes it on.
const FAST_MODE: &str = "ONE_FLASH_FAST_VULKAN";
const POLL: Duration = Duration::from_millis(200);

/// A complete answer has about two kilobytes. A longer one is cut and thereby invalid.
const MAX_ANSWER_BYTES: u64 = 64 * 1024;

/// One start of the engine, for a song or for a check of the graphics card.
pub(super) struct Call<'a> {
    pub executable: &'a Path,
    pub data_root: &'a Path,
    pub timeout: Duration,
}

/// Exit code and standard output of a process that ended by itself.
pub(super) struct Ended {
    pub exit_code: Option<i32>,
    pub stdout: Vec<u8>,
}

impl Call<'_> {
    /// Wait for the engine and report each second. Returning early drops the process, which ends it.
    pub async fn run(
        &self,
        arguments: &[String],
        cancel: &CancellationToken,
        elapsed: impl Fn(u64),
    ) -> Result<Ended> {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let logs = self.data_root.join("logs");
        tokio::fs::create_dir_all(&logs).await?;
        let answer = tempfile::NamedTempFile::new()?;
        let stdout = answer.reopen()?;
        let mut process = OwnedProcess::spawn_configured(
            self.executable,
            arguments,
            &logs.join(LOG),
            |command| {
                command
                    .envs(crate::hardware::vulkan_environment().iter().cloned())
                    .env_remove(FAST_MODE)
                    .stdout(stdout);
            },
        )?;
        let started = Instant::now();
        let mut reported = None;
        loop {
            if let Some(status) = process.status()? {
                return Ok(Ended {
                    exit_code: status.code(),
                    stdout: read_at_most(answer.path(), MAX_ANSWER_BYTES).await?,
                });
            }
            if started.elapsed() >= self.timeout {
                return Err(message("flash_vulkan_timeout"));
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

/// A faulty engine must not fill the memory of the app.
pub(super) async fn read_at_most(file: &Path, bytes: u64) -> std::io::Result<Vec<u8>> {
    let mut content = Vec::new();
    let file = tokio::fs::File::open(file).await?;
    file.take(bytes).read_to_end(&mut content).await?;
    Ok(content)
}
