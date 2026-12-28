mod audio;
mod checkpoint;
pub(super) use checkpoint::Model;

use super::{
    engine,
    model::{FilePin, Profile, RATE},
};
use crate::{
    error::{message, Result},
    state::AppState,
    types::StemEngine,
};
use serde_json::Value;
use std::{
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

const LAUNCHER: &str = "engine/providers/audio.cpp/audiocpp_cli";
const PIN: &str = include_str!("../../../models/audio-cpp-runtime.json");

pub(super) fn version() -> String {
    let pin: Value = serde_json::from_str(PIN).expect("audio.cpp runtime pin");
    pin["version"].as_str().expect("audio.cpp version").into()
}

pub(super) fn launcher(state: &AppState) -> PathBuf {
    let entry = Path::new(LAUNCHER).with_extension(std::env::consts::EXE_EXTENSION);
    crate::engine_packages::resources_for(&state.resources, &state.db.root, &entry).join(entry)
}

pub(super) const BACKEND: &str = if cfg!(target_os = "macos") {
    "metal"
} else {
    "cpu"
};

/// Only Apple Silicon has a persistent choice between engines. On x64 the
/// native CPU path is slower than PyTorch, even without CUDA.
pub(super) fn preference(saved: StemEngine) -> StemEngine {
    if BACKEND == "metal" {
        saved
    } else {
        StemEngine::Pytorch
    }
}

pub(super) fn available(state: &AppState) -> bool {
    engine::supported() && provides(state, &["htdemucs", "htdemucs_6stems"])
}

/// Whether the installed audio.cpp package was built with these model families.
pub(super) fn provides(state: &AppState, families: &[&str]) -> bool {
    let launcher = launcher(state);
    launcher.is_file()
        && families
            .iter()
            .all(|family| spec(&launcher, family).is_file())
}

pub(super) fn spec(launcher: &Path, family: &str) -> PathBuf {
    launcher
        .with_file_name("model_specs")
        .join(format!("{family}.json"))
}

pub(super) struct Separation<'a> {
    pub profile: &'a Profile,
    pub weights: &'a Path,
    pub artifact: &'a FilePin,
    pub staging: &'a Path,
}

impl Separation<'_> {
    async fn infer(
        &self,
        state: &AppState,
        work: &Path,
        cancel: &CancellationToken,
        timeout: Duration,
        phase: &impl Fn(&str),
    ) -> Result<()> {
        let model = Model::for_profile(self.profile).ok_or_else(|| message("stem_parameters"))?;
        let model_dir = work.join("model");
        model.stage(self.profile, self.weights, self.artifact, &model_dir)?;
        let launcher = launcher(state);
        let model_spec = spec(&launcher, model.family);
        let input = work.join("input.wav");
        let mut args = vec![
            OsString::from("--task"),
            "sep".into(),
            "--family".into(),
            model.family.into(),
            "--model".into(),
            model_dir.into_os_string(),
            "--model-spec-override".into(),
            model_spec.into_os_string(),
            "--backend".into(),
            BACKEND.into(),
            "--audio".into(),
            input.into_os_string(),
            "--out-dir".into(),
            work.as_os_str().into(),
        ];
        // Verbose model traces include absolute paths. The CPU launcher logs its backend directly.
        if BACKEND == "metal" {
            args.push("--log".into());
        }
        engine::execute_native(
            state,
            &launcher,
            &args,
            cancel,
            timeout,
            |value| {
                if let Some(stage @ ("loading" | "separating" | "validating")) =
                    value["phase"].as_str()
                {
                    phase(stage);
                }
            },
            engine::NativeTask::Separation,
        )
        .await
    }

    pub(super) async fn run(
        &self,
        state: &AppState,
        input: super::jobs::Recording<'_>,
        outputs: &[String],
        cancel: &CancellationToken,
        timeout: Duration,
        phase: &impl Fn(&str),
    ) -> Result<()> {
        let attempt = tempfile::tempdir_in(self.staging)?;
        let work = attempt.path();
        let start = tokio::time::Instant::now();
        phase("preparing");
        let (source, rate) = (input.path.to_owned(), input.rate);
        let first = input.range.first;
        let range = first..first + input.range.source_frames;
        let frames = input.range.frames;
        let path = work.join("input.wav");
        let token = cancel.clone();
        crate::audio_decode::blocking(move || {
            super::source::project_audio(&source, rate, range, &path, frames, &token)
        })
        .await?;
        self.infer(
            state,
            work,
            cancel,
            timeout.saturating_sub(start.elapsed()),
            phase,
        )
        .await?;
        phase("validating");
        let (roles, outputs) = (self.profile.roles, outputs.to_vec());
        let project = self.staging.to_owned();
        let token = cancel.clone();
        crate::audio_decode::blocking(move || {
            audio::finish(attempt.path(), &project, frames, roles, &outputs, &token)
        })
        .await?;
        if start.elapsed() > timeout {
            return Err(message("stem_engine_timeout"));
        }
        Ok(())
    }
}

/// Load the verified local copy through the same launcher and require every named output.
pub(super) async fn probe(
    state: &AppState,
    profile: &Profile,
    weights: &Path,
    artifact: &FilePin,
    cancel: &CancellationToken,
) -> Result<()> {
    use super::wave::{header, WaveFormat};
    let folder = crate::work_folder::create(&state.db.root)?;
    let work = folder.path();
    let local = work.join(&artifact.file);
    crate::download::ensure_space(work, artifact.bytes + 4 * 1024 * 1024)?;
    engine::copy_verified_asset(weights, &local, &artifact.sha256, cancel).await?;
    let frames = u64::from(RATE / 4);
    let mut signal = Vec::new();
    header(&mut signal, WaveFormat::Float32, frames, RATE, 2)?;
    for frame in 0..frames {
        let phase = std::f32::consts::TAU * frame as f32 / RATE as f32;
        for hz in [220.0, 440.0] {
            WaveFormat::Float32.write_sample(&mut signal, (phase * hz).sin() * 0.2)?;
        }
    }
    fs::write(work.join("input.wav"), signal)?;
    let separation = Separation {
        profile,
        weights: &local,
        artifact,
        staging: work,
    };
    separation
        .infer(state, work, cancel, Duration::from_secs(120), &|_| {})
        .await?;
    for role in profile.roles {
        if super::mix::verify_wave(&work.join(format!("{role}.wav")), frames, cancel)? <= 0.0 {
            return Err(message("stem_model_incompatible"));
        }
    }
    Ok(())
}
