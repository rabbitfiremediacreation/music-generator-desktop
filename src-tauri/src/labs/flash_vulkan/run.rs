use super::{
    answer::{self, Answer},
    report::{Report, Run},
    EngineRequest,
};
use crate::{
    audio_facts,
    engine::{process::OwnedProcess, progress::Progress},
    error::{message, Error, Result},
};
use serde_json::{json, Value};
use std::{
    path::Path,
    time::{Duration, Instant},
};
use tokio_util::sync::CancellationToken;

const LOG: &str = "flash-vulkan.log";
/// Lets the engine use faster Vulkan features that distort lyrics. The app never passes it on.
const FAST_MODE: &str = "ONE_FLASH_FAST_VULKAN";
const POLL: Duration = Duration::from_millis(200);

/// A native engine that renders one song per process.
pub struct Engine<'a> {
    pub executable: &'a Path,
    pub revision: &'a str,
    pub model_folder: &'a Path,
    pub data_root: &'a Path,
    pub timeout: Duration,
}

/// Exit code and standard output of a process that ended by itself.
struct Ended {
    exit_code: Option<i32>,
    stdout: Vec<u8>,
}

impl Engine<'_> {
    /// Render a song and keep a test report of the run, also when it fails.
    pub async fn run(
        &self,
        request: &EngineRequest,
        cancel: &CancellationToken,
        progress: impl Fn(Progress),
    ) -> Result<(Vec<u8>, Value)> {
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        tokio::fs::create_dir_all(self.data_root.join("logs")).await?;
        let started = Instant::now();
        let mut exit_code = None;
        let outcome = self.render(request, cancel, progress, &mut exit_code).await;
        let elapsed_seconds = started.elapsed().as_secs_f64();
        let run = Run {
            engine_revision: self.revision,
            request,
            elapsed_seconds,
            exit_code,
            outcome: outcome.as_ref().map(|(_, answer)| answer),
        };
        if let Err(error) = Report::new(&run).and_then(|report| report.save(self.data_root)) {
            tracing::warn!(%error, "Could not keep the Labs test report");
        }
        let (audio, _) = outcome?;
        let metadata = json!({
            "runtime": "one-ace-flash",
            "runtime_revision": self.revision,
            "runtime_seconds": elapsed_seconds,
            "backend": "vulkan",
        });
        Ok((audio, metadata))
    }

    /// The working folder disappears with everything in it once the process has ended.
    async fn render(
        &self,
        request: &EngineRequest,
        cancel: &CancellationToken,
        progress: impl Fn(Progress),
        exit_code: &mut Option<i32>,
    ) -> Result<(Vec<u8>, Answer)> {
        let work = tempfile::Builder::new()
            .prefix("music-job-")
            .tempdir_in(self.data_root)?;
        let song = work.path().join("song.wav");
        tokio::fs::write(
            work.path().join("request.json"),
            serde_json::to_vec(request)?,
        )
        .await?;
        let ended = self.execute(work.path(), &song, cancel, progress).await?;
        *exit_code = ended.exit_code;
        let answer = answer::read(ended.exit_code, &ended.stdout).map_err(message)?;
        let audio = tokio::fs::read(&song).await.unwrap_or_default();
        audio_facts::duration(&audio).map_err(|_| message("flash_vulkan_invalid_answer"))?;
        Ok((audio, answer))
    }

    /// Returning early drops the process, which ends the engine before the folder is removed.
    async fn execute(
        &self,
        work: &Path,
        song: &Path,
        cancel: &CancellationToken,
        progress: impl Fn(Progress),
    ) -> Result<Ended> {
        let answer = work.join("answer.json");
        let stdout = std::fs::File::create(&answer)?;
        let arguments = self.arguments(&work.join("request.json"), song);
        let log = self.data_root.join("logs").join(LOG);
        let mut process =
            OwnedProcess::spawn_configured(self.executable, &arguments, &log, |command| {
                command
                    .envs(crate::hardware::vulkan_environment().iter().cloned())
                    .env_remove(FAST_MODE)
                    .stdout(stdout);
            })?;
        let started = Instant::now();
        let mut reported = None;
        loop {
            if let Some(status) = process.status()? {
                return Ok(Ended {
                    exit_code: status.code(),
                    stdout: tokio::fs::read(&answer).await?,
                });
            }
            if started.elapsed() >= self.timeout {
                return Err(message("flash_vulkan_timeout"));
            }
            let elapsed_seconds = started.elapsed().as_secs();
            if reported.replace(elapsed_seconds) != Some(elapsed_seconds) {
                progress(Progress {
                    elapsed_seconds,
                    ..Progress::new("generation")
                });
            }
            tokio::select! {
                _ = cancel.cancelled() => return Err(Error::Cancelled),
                _ = tokio::time::sleep(POLL) => {}
            }
        }
    }

    fn arguments(&self, request: &Path, song: &Path) -> Vec<String> {
        let path = |path: &Path| path.to_string_lossy().into_owned();
        vec![
            "generate_audio".into(),
            "--draft".into(),
            "--model".into(),
            path(self.model_folder),
            "--request".into(),
            path(request),
            "--output".into(),
            path(song),
        ]
    }
}
