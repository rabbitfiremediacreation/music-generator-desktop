use super::{
    super::{
        report::{Run, Song},
        song, LabsEngine,
    },
    answer::{self, Answer},
    report::keep_report,
    start::{Ended, Start},
    EngineRequest, LanguageModel, Permission,
};
use crate::{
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
    pub language_model: LanguageModel,
    pub data_root: &'a Path,
    pub timeout: Duration,
    pub permission: Permission<'a>,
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
        let mut ended = None;
        let outcome = self.render(request, cancel, progress, &mut ended).await;
        let elapsed_seconds = started.elapsed().as_secs_f64();
        let run = Run {
            engine: LabsEngine::FlashVulkan,
            engine_revision: self.revision,
            song: Some(Song {
                seconds: request.duration_seconds,
                vocals: request.has_vocals(),
            }),
            elapsed_seconds,
            exit_code: ended.as_ref().and_then(|ended| ended.exit_code),
            failure: outcome.as_ref().err(),
        };
        let answer = outcome.as_ref().ok().map(|(_, answer)| answer);
        keep_report(
            &run,
            Some(self.language_model),
            ended.as_ref(),
            answer,
            self.data_root,
        );
        let (audio, _) = outcome?;
        let metadata = json!({
            "runtime": "one-ace-flash",
            "runtime_revision": self.revision,
            "runtime_seconds": elapsed_seconds,
            "backend": "vulkan",
            "language_model": self.language_model,
        });
        Ok((audio, metadata))
    }

    /// The working folder disappears with everything in it once the process has ended. A song that the engine
    /// made with another language model than the chosen one does not count.
    async fn render(
        &self,
        request: &EngineRequest,
        cancel: &CancellationToken,
        progress: impl Fn(Progress),
        finished: &mut Option<Ended>,
    ) -> Result<(Vec<u8>, Answer)> {
        let work = tempfile::Builder::new()
            .prefix("music-job-")
            .tempdir_in(self.data_root)?;
        let song = work.path().join("song.wav");
        let file = work.path().join("request.json");
        tokio::fs::write(&file, serde_json::to_vec(request)?).await?;
        let start = Start {
            executable: self.executable,
            data_root: self.data_root,
            timeout: self.timeout,
            permission: self.permission,
        };
        let ended = start
            .run(&self.arguments(&file, &song), cancel, |elapsed_seconds| {
                progress(Progress {
                    elapsed_seconds,
                    ..Progress::new("generation")
                });
            })
            .await?;
        let ended = finished.insert(ended);
        let answer = answer::read(ended.exit_code, &ended.stdout).map_err(message)?;
        let audio = song::read(&song, request.duration_seconds..=request.duration_seconds)
            .await
            .filter(|_| answer.language_model == self.language_model)
            .ok_or_else(|| message("flash_vulkan_invalid_answer"))?;
        Ok((audio, answer))
    }

    fn arguments(&self, request: &Path, song: &Path) -> Vec<String> {
        let path = |path: &Path| path.to_string_lossy().into_owned();
        vec![
            "generate_audio".into(),
            "--draft".into(),
            "--model".into(),
            path(self.model_folder),
            "--language-model".into(),
            self.language_model.name().into(),
            "--request".into(),
            path(request),
            "--output".into(),
            path(song),
        ]
    }
}
