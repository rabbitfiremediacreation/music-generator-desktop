//! Labs: let an isolated vocal track sound like one of the user's own RVC voices.
mod base;
mod checkpoint;
pub mod commands;
mod index;
mod library;

#[cfg(all(test, target_os = "macos", target_arch = "aarch64"))]
mod tests;

use super::{
    engine, jobs,
    layer::{self, Layer, LayerStaging},
    model_layer::blocking,
    native, resample,
};
use crate::{
    engine::progress::Progress,
    error::{message, Result},
    runtime::{JobProgress, Operation},
    state::AppState,
};
use serde::{Deserialize, Serialize};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

const FAMILY: &str = "rvc";
const MAX_SEMITONES: i8 = 24;
const MAX_SECONDS: u64 = 600;
const RETRIEVAL_BLEND: &str = "0.5";

#[derive(Deserialize)]
pub struct Request {
    pub voice: String,
    /// Role of the isolated vocal track.
    pub source: String,
    pub semitones: i8,
}

#[derive(Serialize)]
pub struct Overview {
    /// This computer can run voice conversion once the engine package is current.
    pub supported: bool,
    pub engine_ready: bool,
    pub base_installed: bool,
    pub base_installing: bool,
    pub base_bytes: u64,
    pub voices: Vec<library::Voice>,
}

/// The Linux package is built without RVC, and there is no package for Macs with Intel.
const fn supported() -> bool {
    cfg!(any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(windows, target_arch = "x86_64")
    ))
}

fn engine_ready(state: &AppState) -> bool {
    supported() && native::provides(state, &[FAMILY])
}

/// Refuse everything while the Labs switch is off or the engine package cannot convert.
fn ensure_available(state: &AppState) -> Result<()> {
    if !state.db.settings()?.labs_voices {
        return Err(message("labs_disabled"));
    }
    if !engine_ready(state) {
        return Err(message("stem_voice_engine"));
    }
    Ok(())
}

/// Convert one track into a new track of the project. The original is only read.
async fn convert(
    state: &Arc<AppState>,
    project_id: &str,
    request: Request,
    operation: &Operation,
    progress: impl Fn(JobProgress),
) -> Result<Layer> {
    ensure_available(state)?;
    if !base::installed(state)? {
        return Err(message("stem_voice_base"));
    }
    if request.semitones.unsigned_abs() > MAX_SEMITONES as u8 {
        return Err(message("stem_voice_pitch"));
    }
    let job = jobs::get(state, project_id)?;
    let project = job.complete()?;
    if job.request.preview {
        return Err(message("stem_layer_generated_unavailable"));
    }
    if project.frames > u64::from(project.rate) * MAX_SECONDS {
        return Err(message("stem_layer_generated_too_long"));
    }
    let frames = project.frames;
    let source = layer::audio_path(state, &job, &request.source)?;
    let store = Arc::clone(state);
    let voice = blocking(move || library::open(&store.db.root, &request.voice)).await?;
    let title = title(&voice.name, request.semitones);
    let cancel = operation.cancellation();
    operation.start_stem_generation(&title);
    let report = |phase| {
        if let Some(update) = operation.report(Progress::new(phase), percent(phase)) {
            progress(update);
        }
    };
    report("starting");
    state.stop_engine();
    let staging = LayerStaging::new(state, frames)?.mark_generated();
    let work = crate::work_folder::create(&state.db.root)?;
    let launcher = native::launcher(state);
    let description = native::spec(&launcher, FAMILY);
    let conversion = Conversion {
        description: base::stage(state, &description, work.path(), &cancel).await?,
        models: work.path(),
        voice,
        semitones: request.semitones,
        source,
        output: work.path().join("converted.wav"),
    };
    let minutes = state.db.settings()?.timeout_minutes.clamp(1.0, 24.0 * 60.0);
    engine::execute_native(
        state,
        &launcher,
        &conversion.arguments(),
        &cancel,
        Duration::from_secs_f64(minutes * 60.0),
        |event| {
            if let Some(phase) = phase(&event) {
                report(phase);
            }
        },
        "stem_voice_failed",
    )
    .await?;
    report("saving");
    let store = Arc::clone(state);
    let project_id = project_id.to_owned();
    let source_id = job.source.id;
    let layer = blocking(move || {
        let audio = std::fs::read(&conversion.output)?;
        resample::align_generated(&audio, &staging.audio(), frames, &cancel)?;
        staging.publish(&store, &project_id, &source_id, title, frames, &cancel)
    })
    .await?;
    report("complete");
    Ok(layer)
}

/// Voice and pitch in the track name keep several results apart.
fn title(voice: &str, semitones: i8) -> String {
    if semitones == 0 {
        voice.to_owned()
    } else {
        format!("{voice} {semitones:+}")
    }
}

fn phase(event: &serde_json::Value) -> Option<&'static str> {
    match event["phase"].as_str()? {
        "loading" => Some("loading"),
        "converting" => Some("converting"),
        _ => None,
    }
}

/// The engine does not count its steps, so only the known stages move the bar.
fn percent(phase: &str) -> u8 {
    match phase {
        "loading" => 10,
        "converting" => 20,
        "saving" => 95,
        "complete" => 100,
        _ => 0,
    }
}

struct Conversion<'a> {
    description: PathBuf,
    models: &'a Path,
    voice: library::Files,
    semitones: i8,
    source: PathBuf,
    output: PathBuf,
}

impl Conversion<'_> {
    fn arguments(&self) -> Vec<OsString> {
        let backend = if cfg!(target_os = "macos") {
            "metal"
        } else {
            "vulkan"
        };
        let mut arguments: Vec<OsString> = vec![
            "--task".into(),
            "vc".into(),
            "--family".into(),
            FAMILY.into(),
            "--backend".into(),
            backend.into(),
        ];
        for (flag, path) in [
            ("--model", self.models),
            ("--model-spec-override", &self.description),
            ("--audio", &self.source),
            ("--out", &self.output),
        ] {
            arguments.extend([flag.into(), path.into()]);
        }
        let mut option = |name: &str, value: OsString| {
            let mut pair = OsString::from(format!("{name}="));
            pair.push(value);
            arguments.extend(["--request-option".into(), pair]);
        };
        option("voice_model_path", self.voice.checkpoint.clone().into());
        option("semitone_shift", self.semitones.to_string().into());
        if let Some(index) = &self.voice.index {
            option("retrieval_index_file", index.into());
            option("retrieval_blend", RETRIEVAL_BLEND.into());
        }
        arguments
    }
}
