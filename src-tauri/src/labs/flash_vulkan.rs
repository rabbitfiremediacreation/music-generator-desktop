//! ACE Music v1 Flash on the native Vulkan engine by OpenNativeEngines: one process per song,
//! without the publisher's service, Python or network access.
use crate::{
    catalog::{
        Catalog, GenerationCapabilities, NativeRuntime, ProviderProfile, Selection, TestedPlatform,
    },
    engine::{native::wav_metadata, progress::Progress},
    error::Result,
    types::{GenerateRequest, Settings},
};
use serde_json::Value;
use std::{path::Path, time::Duration};
use tokio_util::sync::CancellationToken;

mod answer;
mod check;
pub(crate) mod commands;
#[cfg(all(
    test,
    any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "windows", target_arch = "x86_64")
    )
))]
pub(crate) mod gates;
mod language_model;
mod report;
mod request;
mod run;
mod start;

pub use super::Permission;
pub use check::Check;
pub use language_model::LanguageModel;
pub(crate) use request::text_budget;
pub use request::EngineRequest;
pub use run::Engine;

/// The engine renders up to 30.72 seconds. The app offers whole seconds.
const MAX_SECONDS: u32 = 30;
/// How long a slow graphics card needs is unknown, so a shorter time limit does not apply here.
const MINIMUM_TIMEOUT_MINUTES: f64 = 120.0;
/// A computer sold with 16 GB reports slightly less.
const MINIMUM_RAM_BYTES: u64 = 15 << 30;

pub(crate) fn matches(selection: &Selection) -> bool {
    LanguageModel::of(selection).is_some()
}

/// The engine this app was built with, also read by `prepare-flash-vulkan.mjs`.
fn runtime() -> NativeRuntime {
    serde_json::from_str(include_str!("../../../models/flash-vulkan-runtime.json"))
        .expect("embedded Vulkan engine pin")
}

/// One profile per language model.
pub(super) fn profiles(catalog: &Catalog) -> Vec<ProviderProfile> {
    LanguageModel::ALL
        .into_iter()
        .filter_map(|language_model| profile(catalog, language_model))
        .collect()
}

fn profile(catalog: &Catalog, language_model: LanguageModel) -> Option<ProviderProfile> {
    let official = catalog.profile(&language_model.official())?;
    let target = |os: &str, arch: &str| TestedPlatform {
        os: os.into(),
        arch: arch.into(),
        backend: "vulkan".into(),
        minimum_ram_bytes: MINIMUM_RAM_BYTES,
        minimum_vram_bytes: None,
    };
    Some(ProviderProfile {
        selection: language_model.selection(),
        name: format!(
            "ACE Music v1 Flash (Labs, Vulkan, {})",
            language_model.name()
        ),
        capabilities: GenerationCapabilities {
            min_duration: 1,
            max_duration: MAX_SECONDS,
            max_variants: 1,
            flash_service: false,
            inference: None,
            ..official.capabilities.clone()
        },
        runtime: runtime(),
        platforms: vec![target("windows", "x86_64"), target("macos", "aarch64")],
        experimental: true,
        ..official.clone()
    })
}

/// Render a queued song.
#[allow(clippy::too_many_arguments)]
pub(super) async fn generate(
    executable: &Path,
    data_root: &Path,
    settings: &Settings,
    language_model: LanguageModel,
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
        model_folder: &Path::new(&settings.models_dir).join(crate::flash::MODEL_FOLDER),
        language_model,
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
