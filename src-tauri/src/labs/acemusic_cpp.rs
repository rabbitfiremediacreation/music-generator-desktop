//! ACE Music v1 Flash on acemusic.cpp by ServeurpersoCom: one process per song, on Vulkan and with
//! weights that this developer converted, without the publisher's service, Python or network access.
use crate::{
    catalog::{
        Asset, Catalog, GenerationCapabilities, NativeRuntime, ProviderProfile, Selection,
        TestedPlatform, UpstreamSource,
    },
    engine::{native::wav_metadata, progress::Progress},
    error::Result,
    types::{GenerateRequest, Settings},
};
use serde::Deserialize;
use serde_json::Value;
use std::{path::Path, time::Duration};
use tokio_util::sync::CancellationToken;

mod check;
pub(crate) mod commands;
#[cfg(all(
    test,
    any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "windows", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "x86_64")
    )
))]
pub(crate) mod gates;
mod output;
mod quantization;
mod report;
mod request;
mod run;
mod stages;
mod start;

pub use super::Permission;
pub use check::Check;
pub use quantization::Quantization;
pub(crate) use request::text_budget;
pub use request::{AcemusicCppOptions, EngineRequest};
pub use run::Engine;

/// The official profile, which this one takes its abilities and terms from.
const OFFICIAL: &str = "ace-music-flash-bf16";
const MAX_SECONDS: u32 = 600;
const MIN_SECONDS: u32 = 5;
/// How long a slow graphics card needs for ten minutes of music is unknown, so a shorter limit does not apply.
const MINIMUM_TIMEOUT_MINUTES: f64 = 240.0;
/// A computer sold with 16 GB reports slightly less. The need of the engine is not measured yet.
const MINIMUM_RAM_BYTES: u64 = 15 << 30;

/// The converted files and where they come from.
#[derive(Deserialize)]
struct Models {
    source: UpstreamSource,
    models: Vec<Asset>,
}

fn pinned() -> Models {
    serde_json::from_str(include_str!("../../../models/acemusic-cpp-models.json"))
        .expect("embedded acemusic.cpp models")
}

/// The engine this app was built with, also read by `prepare-acemusic-cpp.mjs`.
fn runtime() -> NativeRuntime {
    serde_json::from_str(include_str!("../../../models/acemusic-cpp-runtime.json"))
        .expect("embedded acemusic.cpp engine pin")
}

pub(super) fn models() -> Vec<Asset> {
    pinned().models
}

pub(crate) fn matches(selection: &Selection) -> bool {
    Quantization::of(selection).is_some()
}

/// One profile per quantization.
pub(super) fn profiles(catalog: &Catalog) -> Vec<ProviderProfile> {
    let official = catalog
        .profiles
        .iter()
        .find(|profile| profile.selection.synthesis == OFFICIAL);
    official.map_or_else(Vec::new, |official| {
        Quantization::ALL
            .map(|quantization| profile(official, quantization))
            .into()
    })
}

fn profile(official: &ProviderProfile, quantization: Quantization) -> ProviderProfile {
    let Models { source, models } = pinned();
    let target = |os: &str, arch: &str| TestedPlatform {
        os: os.into(),
        arch: arch.into(),
        backend: "vulkan".into(),
        minimum_ram_bytes: MINIMUM_RAM_BYTES,
        minimum_vram_bytes: None,
    };
    ProviderProfile {
        selection: quantization.selection(),
        name: format!(
            "ACE Music v1 Flash (Labs, acemusic.cpp, {})",
            quantization.name()
        ),
        files: models
            .into_iter()
            .filter(|model| quantization.uses(model))
            .map(|model| model.file)
            .collect(),
        capabilities: GenerationCapabilities {
            min_duration: MIN_SECONDS,
            max_duration: MAX_SECONDS,
            max_variants: 1,
            flash_service: false,
            inference: None,
            ..official.capabilities.clone()
        },
        runtime: runtime(),
        upstream_sources: vec![source],
        platforms: vec![
            target("windows", "x86_64"),
            target("linux", "x86_64"),
            target("macos", "aarch64"),
        ],
        experimental: true,
        ..official.clone()
    }
}

/// Render a queued song.
#[allow(clippy::too_many_arguments)]
pub(super) async fn generate(
    executable: &Path,
    data_root: &Path,
    settings: &Settings,
    quantization: Quantization,
    params: &Value,
    permission: Permission<'_>,
    cancel: &CancellationToken,
    progress: impl Fn(Progress),
) -> Result<(Vec<u8>, String, Value)> {
    let request: GenerateRequest = serde_json::from_value(params.clone())?;
    let caption = crate::model_conditioning::saved(params).unwrap_or(&request.caption);
    let minutes = settings.timeout_minutes.max(MINIMUM_TIMEOUT_MINUTES);
    let engine = Engine {
        executable,
        revision: &runtime().revision,
        models_dir: Path::new(&settings.models_dir),
        quantization,
        data_root,
        timeout: Duration::from_secs_f64(minutes * 60.0),
        permission,
    };
    let request = EngineRequest::new(&request, caption)?;
    let (audio, mut metadata) = engine.run(&request, cancel, progress).await?;
    metadata["seed"] = params["seed"].clone();
    let metadata = wav_metadata(&audio, params, metadata)?;
    Ok((audio, "wav".into(), metadata))
}
