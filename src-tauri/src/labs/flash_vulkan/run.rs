use super::{
    answer::{self, Answer},
    call::Call,
    report::{Report, Run},
    EngineRequest,
};
use crate::{
    audio_facts,
    engine::progress::Progress,
    error::{message, Error, Result},
};
use serde_json::{json, Value};
use std::{
    path::Path,
    time::{Duration, Instant},
};
use tokio_util::sync::CancellationToken;

/// A native engine that renders one song per process.
pub struct Engine<'a> {
    pub executable: &'a Path,
    pub revision: &'a str,
    pub model_folder: &'a Path,
    pub data_root: &'a Path,
    pub timeout: Duration,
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
        let file = work.path().join("request.json");
        tokio::fs::write(&file, serde_json::to_vec(request)?).await?;
        let call = Call {
            executable: self.executable,
            data_root: self.data_root,
            timeout: self.timeout,
        };
        let ended = call
            .run(&self.arguments(&file, &song), cancel, |elapsed_seconds| {
                progress(Progress {
                    elapsed_seconds,
                    ..Progress::new("generation")
                });
            })
            .await?;
        *exit_code = ended.exit_code;
        let answer = answer::read(ended.exit_code, &ended.stdout).map_err(message)?;
        let audio = tokio::fs::read(&song).await.unwrap_or_default();
        audio_facts::duration(&audio).map_err(|_| message("flash_vulkan_invalid_answer"))?;
        Ok((audio, answer))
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
