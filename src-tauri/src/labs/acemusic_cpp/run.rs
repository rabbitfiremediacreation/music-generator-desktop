use super::{
    super::{
        report::{Run, Song},
        song, LabsEngine,
    },
    quantization::Weights,
    report::Details,
    stages::Stages,
    start::{Start, DEVICE},
    EngineRequest, Permission, Quantization,
};
use crate::{
    engine::progress::Progress,
    error::{Error, Result},
};
use serde_json::{json, Value};
use std::{
    path::Path,
    time::{Duration, Instant},
};
use tokio_util::sync::CancellationToken;

/// `am-synth`, which renders one song per process.
pub struct Engine<'a> {
    pub executable: &'a Path,
    pub revision: &'a str,
    /// The user's model folder.
    pub models_dir: &'a Path,
    pub quantization: Quantization,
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
        let audio = self.render(request, cancel, progress, started).await?;
        let metadata = json!({
            "runtime": "acemusic.cpp",
            "runtime_revision": self.revision,
            "runtime_seconds": started.elapsed().as_secs_f64(),
            "backend": "vulkan",
            "quantization": self.quantization,
            "low_vram": request.low_vram,
        });
        Ok((audio, metadata))
    }

    /// The working folder disappears with everything in it once the process has ended. The engine also
    /// leaves a copy of the request there.
    async fn render(
        &self,
        request: &EngineRequest,
        cancel: &CancellationToken,
        progress: impl Fn(Progress),
        started: Instant,
    ) -> Result<Vec<u8>> {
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
        let arguments = self.arguments(request, &file, &song);
        let stages = Stages::new(request.duration);
        let (ended, outcome) = start.run(&arguments, stages, cancel, progress).await?;
        let outcome = match outcome {
            Err(error) => Err(error),
            Ok(()) if ended.exit_code != Some(0) => Err(error(ended.failure())),
            // The model may end a song early, but never late.
            Ok(()) => song::read(&song, 1..=request.duration)
                .await
                .ok_or_else(|| error("invalid_answer")),
        };
        Run {
            engine: LabsEngine::AcemusicCpp,
            engine_revision: self.revision,
            song: Some(Song {
                seconds: request.duration,
                vocals: request.has_vocals(),
            }),
            elapsed_seconds: started.elapsed().as_secs_f64(),
            exit_code: ended.exit_code,
            failure: outcome.as_ref().err(),
        }
        .keep_report(
            Details::of_song(&ended, self.quantization, request.low_vram),
            self.data_root,
        );
        outcome
    }

    fn arguments(&self, request: &EngineRequest, file: &Path, song: &Path) -> Vec<String> {
        let Weights {
            language,
            dit,
            decoder,
        } = self.quantization.weights(self.models_dir);
        let files = [
            ("--request", file),
            ("--lm", &language),
            ("--dit", &dit),
            ("--decoder", &decoder),
            ("--out", song),
        ];
        let mut arguments = vec!["--device".into(), DEVICE.into()];
        for (name, path) in files {
            arguments.extend([name.into(), path.to_string_lossy().into_owned()]);
        }
        if request.low_vram {
            arguments.push("--low-vram".into());
        }
        arguments
    }
}

fn error(reason: &str) -> Error {
    LabsEngine::AcemusicCpp.error(reason)
}
