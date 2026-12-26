use super::{catalog, platform::TestedPlatform, required, Catalog, Selection};
use crate::{
    error::{message, Result},
    hardware::Hardware,
    types::OutputKind,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssetSource {
    /// Hugging Face repository in owner/name form.
    pub repository: String,
    pub revision: String,
    pub path: String,
}

impl AssetSource {
    pub fn url(&self) -> String {
        format!(
            "https://huggingface.co/{}/resolve/{}/{}",
            self.repository, self.revision, self.path
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpstreamSource {
    pub id: String,
    pub role: String,
    pub repository: String,
    pub revision: String,
    pub license: String,
    pub license_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_url: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub gated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IntegerRange {
    pub min: u32,
    pub max: u32,
    pub default: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FloatRange {
    pub min: f64,
    pub max: f64,
    pub default: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct InferenceControls {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<IntegerRange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<FloatRange>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GenerationCapabilities {
    pub min_duration: u32,
    pub max_duration: u32,
    /// Model limit for a fixed starting seed. Random variants are separate queue jobs.
    pub max_variants: u32,
    pub prompt: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub style_description: bool,
    pub lyrics: bool,
    pub lyrics_required: bool,
    pub instrumental: bool,
    /// Warn clients that the conditioning may still produce vocals.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub instrumental_experimental: bool,
    pub bpm: bool,
    pub advanced: bool,
    pub analysis: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub reference_audio: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub yue2_options: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flash_options: bool,
    /// Flash through the publisher's service, which also offers retakes and transposition.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flash_service: bool,
    /// Set while the Labs switch widens the sound effects model. The catalog and the pins of a song
    /// never contain it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sound_effects: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_seed: Option<u32>,
    #[serde(default, skip_serializing_if = "OutputKind::is_audio")]
    pub output_kind: OutputKind,
    /// For metered profiles, allowed counts of 4/4 bars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bars: Option<Vec<u32>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inference: Option<InferenceControls>,
}

impl GenerationCapabilities {
    pub fn ace_step() -> Self {
        Self {
            min_duration: 10,
            max_duration: 600,
            max_variants: 50,
            prompt: true,
            style_description: false,
            lyrics: true,
            lyrics_required: false,
            instrumental: true,
            instrumental_experimental: false,
            bpm: true,
            advanced: true,
            analysis: true,
            reference_audio: false,
            yue2_options: false,
            flash_options: false,
            flash_service: false,
            sound_effects: false,
            max_seed: None,
            output_kind: OutputKind::Audio,
            bars: None,
            inference: Some(InferenceControls {
                steps: None,
                cfg_scale: Some(FloatRange {
                    min: 0.0,
                    max: 20.0,
                    default: 1.0,
                    step: Some(0.1),
                }),
            }),
        }
    }

    pub fn step_range(&self) -> Option<&IntegerRange> {
        self.inference
            .as_ref()
            .and_then(|inference| inference.steps.as_ref())
    }

    pub fn cfg_range(&self) -> Option<&FloatRange> {
        self.inference
            .as_ref()
            .and_then(|inference| inference.cfg_scale.as_ref())
    }

    pub fn allows_inference_steps(&self) -> bool {
        self.advanced || self.step_range().is_some()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeComponent {
    pub name: String,
    pub revision: String,
    pub source: String,
    pub license: String,
    pub license_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NativeRuntime {
    pub name: String,
    pub revision: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub source: String,
    pub license: String,
    pub license_url: String,
    /// Path within the application's resource directory. Native executables omit the Windows suffix.
    pub executable: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub packaged_executable: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub components: Vec<RuntimeComponent>,
    /// Optional Python venv interpreter, relative to the application data directory.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interpreter: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installer: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_files: Vec<String>,
    /// Part of Open Native Engines (ONE), which run without Python and are preferred.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub open_native: bool,
}

impl NativeRuntime {
    pub(crate) fn resources(&self, bundled: &Path, data_root: &Path) -> PathBuf {
        crate::engine_packages::resources_for(bundled, data_root, &self.packaged_entry())
    }

    /// Runner path inside an engine package, with the Windows suffix.
    pub(crate) fn packaged_entry(&self) -> PathBuf {
        self.packaged_executable.as_ref().map_or_else(
            || self.executable(Path::new("")),
            |path| format!("{path}{}", std::env::consts::EXE_SUFFIX).into(),
        )
    }

    pub(crate) fn packaged_runner(&self, resources: &Path) -> Option<PathBuf> {
        self.packaged_executable.as_ref()?;
        let path = resources.join(self.packaged_entry());
        path.is_file().then_some(path)
    }

    pub fn executable(&self, resources: &Path) -> PathBuf {
        let executable = resources.join(&self.executable);
        if cfg!(windows) && self.interpreter.is_none() {
            executable.with_extension("exe")
        } else {
            executable
        }
    }

    pub fn interpreter(&self, data_root: &Path) -> Option<PathBuf> {
        self.interpreter.as_ref().map(|path| data_root.join(path))
    }

    fn files_ready(&self, resources: &Path) -> bool {
        if self.packaged_executable.is_some() && crate::engine_packages::managed() {
            return self.packaged_runner(resources).is_some();
        }
        self.executable(resources).is_file()
            && self
                .required_files
                .iter()
                .all(|file| resources.join(file).is_file())
    }

    fn interpreter_ready(&self, resources: &Path, data_root: &Path) -> bool {
        if self.packaged_runner(resources).is_some() {
            return true;
        }
        let Some(executable) = self.interpreter(data_root) else {
            return true;
        };
        let Some(venv) = executable.parent().and_then(Path::parent) else {
            return false;
        };
        // A Homebrew upgrade can remove the exact CPython used to initialize the venv.
        executable.is_file()
            && std::fs::read_to_string(venv.join("pyvenv.cfg")).is_ok_and(|config| {
                config
                    .lines()
                    .find_map(|line| line.strip_prefix("executable = "))
                    .is_some_and(|base| Path::new(base).is_file())
            })
    }

    /// Terminal command for a development checkout. The setup script supports only macOS.
    pub fn install_command(&self, resources: &Path, data_root: &Path) -> Option<String> {
        fn quote(path: &Path) -> String {
            format!("'{}'", path.to_string_lossy().replace('\'', "'\\''"))
        }
        if !cfg!(target_os = "macos")
            || (self.packaged_executable.is_some() && crate::engine_packages::managed())
        {
            return None;
        }
        let setup = resources.join(self.installer.as_ref()?);
        (setup.is_file() && !self.interpreter_ready(resources, data_root))
            .then(|| format!("/bin/bash {} {}", quote(&setup), quote(data_root)))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usage {
    pub model_use: String,
    pub redistribution: String,
    pub outputs: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub noncommercial_evaluation: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy_url: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Acquisition {
    #[default]
    Download,
    Manual,
}

/// What the engine of a profile lets the user choose deep in the settings. The app shows only what
/// is listed here.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineSettings {
    pub dit_precision: Vec<crate::flash::DitPrecision>,
    pub low_vram: bool,
    /// Computers with less memory always run the engine with Low VRAM and start with a smaller DiT.
    pub low_vram_below_ram_bytes: u64,
}

impl EngineSettings {
    /// Whether the engine keeps only the models in memory that are computing: because the user
    /// `chose` it, or because this computer has no room for all of them.
    pub(crate) fn low_vram_on(&self, chose: bool, hardware: &Hardware) -> bool {
        self.low_vram && (chose || self.short_of_memory(hardware.ram_bytes))
    }

    pub(crate) fn short_of_memory(&self, ram_bytes: u64) -> bool {
        ram_bytes < self.low_vram_below_ram_bytes
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderProfile {
    pub selection: Selection,
    pub name: String,
    /// Planning estimate for this weight set, including inference and system headroom.
    pub estimated_ram_bytes: u64,
    pub files: Vec<String>,
    pub capabilities: GenerationCapabilities,
    pub runtime: NativeRuntime,
    /// Not among the capabilities: those are pinned with every song.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine_settings: Option<EngineSettings>,
    pub upstream_sources: Vec<UpstreamSource>,
    pub usage: Usage,
    pub platforms: Vec<TestedPlatform>,
    /// Targets for explicitly packaged evaluation builds whose hardware acceptance is pending.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub evaluation_platforms: Vec<TestedPlatform>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub runtime_note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release_hold: Option<String>,
    #[serde(default)]
    pub acquisition: Acquisition,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub expert_only: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub experimental: bool,
}

impl ProviderProfile {
    pub(crate) fn engine_installed(&self, bundled: &Path, data_root: &Path) -> bool {
        if self.capabilities.flash_service {
            return crate::flash::runtime::installed(data_root);
        }
        let resources = self.runtime.resources(bundled, data_root);
        self.runtime.files_ready(&resources)
            && self.runtime.interpreter_ready(&resources, data_root)
    }

    /// Whether the engine runs this profile but is older than the one this app was built with.
    pub(crate) fn engine_update_available(&self, bundled: &Path, data_root: &Path) -> bool {
        self.engine_installed(bundled, data_root)
            && crate::engine_packages::update_available(data_root, &self.runtime.packaged_entry())
    }

    pub(super) fn ensure_released(&self) -> Result<()> {
        if let Some(reason) = &self.release_hold {
            return Err(message(reason.clone()));
        }
        Ok(())
    }

    /// The tested target this hardware runs. For the publisher's Flash service, a system without a
    /// runtime release reports that reason instead, such as Windows while it is withheld (#502).
    pub fn platform(&self, hardware: &Hardware) -> Result<&TestedPlatform> {
        let targets = self.platforms.iter().chain(&self.evaluation_platforms);
        let platform =
            super::platform::matching(targets, hardware, !self.evaluation_platforms.is_empty());
        if platform.is_err() && self.capabilities.flash_service {
            crate::flash::runtime::ensure_offered()?;
        }
        platform
    }

    pub fn ensure_runtime(
        &self,
        resources: &Path,
        data_root: &Path,
        hardware: &Hardware,
    ) -> Result<()> {
        self.ensure_released()?;
        self.platform(hardware)?;
        crate::flash::consent::ensure(&self.selection.provider, data_root)?;
        if self.capabilities.flash_service {
            return crate::flash::runtime::installed(data_root)
                .then_some(())
                .ok_or_else(|| message("engine_install_required"));
        }
        let resources = self.runtime.resources(resources, data_root);
        if !self.runtime.files_ready(&resources) {
            if !self.evaluation_platforms.is_empty() {
                return Err(message(
                    "This build does not include the optional evaluation runner.",
                ));
            }
            return Err(message("engine_install_required"));
        }
        if !self.runtime.interpreter_ready(&resources, data_root) {
            return Err(message("text2midi_runtime_required"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelPin {
    pub file: String,
    pub sha256: String,
    pub bytes: u64,
    pub source: Option<AssetSource>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GenerationProfile {
    pub provider: String,
    pub runtime: String,
    pub runtime_revision: String,
    pub model_revision: String,
    pub capabilities: GenerationCapabilities,
    pub files: Vec<ModelPin>,
}

impl Catalog {
    pub fn profile(&self, selection: &Selection) -> Option<&ProviderProfile> {
        self.with_labs()
            .find(|profile| &profile.selection == selection)
    }

    /// Every profile whose files can be on this computer, also those that clients never see.
    pub(super) fn with_labs(&self) -> impl Iterator<Item = &ProviderProfile> {
        self.profiles.iter().chain(&self.labs)
    }
}

pub fn capabilities(selection: &Selection) -> Result<GenerationCapabilities> {
    if selection.provider == "ace-step" {
        return Ok(GenerationCapabilities::ace_step());
    }
    catalog()
        .profile(selection)
        .map(|profile| profile.capabilities.clone())
        .ok_or_else(|| message("Unknown model profile"))
}

pub fn ensure_runtime(selection: &Selection, resources: &Path, data_root: &Path) -> Result<()> {
    if selection.provider == "ace-step" {
        return crate::engine::engine_path(&crate::engine_packages::ace_resources(
            resources, data_root,
        ))
        .is_file()
        .then_some(())
        .ok_or_else(|| message("engine_install_required"));
    }
    let catalog = catalog();
    catalog
        .profile(selection)
        .ok_or_else(|| message("Unknown model profile"))?
        .ensure_runtime(resources, data_root, crate::hardware::inspect())
}

pub fn generation_profile(selection: &Selection) -> Result<GenerationProfile> {
    let catalog = catalog();
    let (runtime, runtime_revision, model_revision) =
        if let Some(profile) = catalog.profile(selection) {
            (
                profile.runtime.name.clone(),
                profile.runtime.revision.clone(),
                profile
                    .upstream_sources
                    .first()
                    .map(|source| source.revision.clone())
                    .unwrap_or_else(|| catalog.revision.clone()),
            )
        } else {
            let manifest = crate::manifest::manifest();
            (
                "acestep.cpp".into(),
                manifest.engines[std::env::consts::OS]["revision"]
                    .as_str()
                    .ok_or_else(|| message("Unknown ACE-Step runtime platform"))?
                    .into(),
                catalog.revision,
            )
        };
    Ok(GenerationProfile {
        provider: selection.provider.clone(),
        runtime,
        runtime_revision,
        model_revision,
        capabilities: capabilities(selection)?,
        files: required(selection)?
            .into_iter()
            .map(|model| ModelPin {
                file: model.file,
                sha256: model.sha256,
                bytes: model.estimated_bytes,
                source: model.source,
            })
            .collect(),
    })
}
