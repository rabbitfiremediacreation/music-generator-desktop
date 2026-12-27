use crate::{
    error::{message, Result},
    types::{Settings, StemEngine, UpdateStream},
};
use std::path::Path;

#[derive(Default, serde::Deserialize)]
#[serde(default)]
pub struct SettingsPatch {
    pub expert_mode: Option<bool>,
    pub generate_cover_art: Option<bool>,
    pub labs_new_lyrics: Option<bool>,
    pub labs_voices: Option<bool>,
    pub labs_older_gpus: Option<bool>,
    pub labs_flash_vulkan: Option<bool>,
    pub labs_acemusic_cpp: Option<bool>,
    pub labs_training: Option<bool>,
    pub labs_vst3: Option<bool>,
    pub labs_debug_tools: Option<bool>,
    pub labs_sound_effects: Option<bool>,
    pub labs_rerecord: Option<bool>,
    pub labs_chord_sheet: Option<bool>,
    pub labs_lead_sheet: Option<bool>,
    pub update_stream: Option<UpdateStream>,
    pub cpu_iteration_behavior: Option<crate::types::CpuIterationBehavior>,
    pub stem_engine: Option<StemEngine>,
    pub flash_dit_precision: Option<crate::flash::DitPrecision>,
    pub flash_low_vram: Option<bool>,
    pub lm_device: Option<String>,
    pub export_format: Option<String>,
    pub timeout_minutes: Option<f64>,
    pub dit: Option<String>,
    pub songs_dir: Option<String>,
    pub models_dir: Option<String>,
}

impl SettingsPatch {
    pub(super) fn preferences_only(&self) -> bool {
        (self.expert_mode.is_some()
            || self.generate_cover_art.is_some()
            || self.labs_new_lyrics.is_some()
            || self.labs_voices.is_some()
            || self.labs_older_gpus.is_some()
            || self.labs_flash_vulkan.is_some()
            || self.labs_acemusic_cpp.is_some()
            || self.labs_training.is_some()
            || self.labs_vst3.is_some()
            || self.labs_debug_tools.is_some()
            || self.labs_sound_effects.is_some()
            || self.labs_rerecord.is_some()
            || self.labs_chord_sheet.is_some()
            || self.labs_lead_sheet.is_some()
            || self.cpu_iteration_behavior.is_some()
            || self.stem_engine.is_some()
            || self.flash_dit_precision.is_some()
            || self.flash_low_vram.is_some()
            || self.update_stream.is_some())
            && self.lm_device.is_none()
            && self.export_format.is_none()
            && self.timeout_minutes.is_none()
            && self.dit.is_none()
            && self.songs_dir.is_none()
            && self.models_dir.is_none()
    }

    /// Changing the model folder must not race model downloads into the old folder.
    pub(super) fn operation_kind(&self) -> crate::runtime::OperationKind {
        if self.models_dir.is_some() {
            crate::runtime::OperationKind::ModelFolder
        } else {
            crate::runtime::OperationKind::Settings
        }
    }

    pub(super) fn apply(
        self,
        mut settings: Settings,
        root: &Path,
        resources: &Path,
    ) -> Result<Settings> {
        let selection_changed = self.dit.is_some();
        if let Some(enabled) = self.expert_mode {
            settings.expert_mode = enabled;
        }
        if let Some(enabled) = self.generate_cover_art {
            settings.generate_cover_art = enabled;
        }
        if let Some(enabled) = self.labs_new_lyrics {
            settings.labs_new_lyrics = enabled;
        }
        if let Some(enabled) = self.labs_voices {
            settings.labs_voices = enabled;
        }
        if let Some(enabled) = self.labs_older_gpus {
            settings.labs_older_gpus = enabled;
        }
        if let Some(enabled) = self.labs_flash_vulkan {
            settings.labs_flash_vulkan = enabled;
        }
        if let Some(enabled) = self.labs_acemusic_cpp {
            settings.labs_acemusic_cpp = enabled;
        }
        if let Some(enabled) = self.labs_training {
            settings.labs_training = enabled;
        }
        if let Some(enabled) = self.labs_vst3 {
            settings.labs_vst3 = enabled;
        }
        if let Some(enabled) = self.labs_debug_tools {
            settings.labs_debug_tools = enabled;
        }
        if let Some(enabled) = self.labs_sound_effects {
            settings.labs_sound_effects = enabled;
        }
        if let Some(enabled) = self.labs_rerecord {
            settings.labs_rerecord = enabled;
        }
        if let Some(enabled) = self.labs_chord_sheet {
            settings.labs_chord_sheet = enabled;
        }
        if let Some(enabled) = self.labs_lead_sheet {
            settings.labs_lead_sheet = enabled;
        }
        if let Some(behavior) = self.cpu_iteration_behavior {
            settings.cpu_iteration_behavior = behavior;
        }
        if let Some(engine) = self.stem_engine {
            settings.stem_engine = engine;
        }
        if let Some(precision) = self.flash_dit_precision {
            settings.flash_dit_precision = precision;
        }
        if let Some(enabled) = self.flash_low_vram {
            settings.flash_low_vram = enabled;
        }
        if let Some(stream) = self.update_stream {
            settings.update_stream = stream;
        }
        if let Some(device) = self.lm_device {
            settings.lm_device = device;
        }
        if let Some(format) = self.export_format {
            let selected = crate::audio_export::AudioFormat::parse(&format)?;
            if format != settings.export_format
                && !crate::audio_export::available(resources).contains(&selected)
            {
                return Err(message("audio_export_format_unavailable"));
            }
            settings.export_format = format;
        }
        if let Some(timeout) = self.timeout_minutes {
            settings.timeout_minutes = timeout;
        }
        if let Some(dit) = self.dit {
            settings.dit = dit;
            settings.synthesis_model.clear();
        }
        if let Some(dir) = self.songs_dir {
            settings.songs_dir = folder_or_default(dir, root, "songs");
        }
        if let Some(dir) = self.models_dir {
            settings.models_dir = folder_or_default(dir, root, "models");
        }
        validate_settings(&settings)?;
        if selection_changed {
            crate::catalog::ensure_allowed(
                &crate::catalog::Selection::from_settings(&settings),
                settings.expert_mode,
            )?;
        }
        if selection_changed
            && settings.synthesis_model.is_empty()
            && settings.dit == "xl"
            && !Path::new(&settings.models_dir)
                .join("acestep-v15-xl-sft-Q8_0.gguf")
                .is_file()
        {
            return Err(message("Download the XL model in model setup first"));
        }
        Ok(settings)
    }
}

/// An empty folder field restores the folder of that name inside the data root.
fn folder_or_default(dir: String, root: &Path, name: &str) -> String {
    if dir.is_empty() {
        root.join(name).to_string_lossy().into()
    } else {
        dir
    }
}

pub fn validate_settings(settings: &Settings) -> Result<()> {
    if !["auto", "cpu"].contains(&settings.lm_device.as_str()) {
        return Err(message("Unknown language model device"));
    }
    crate::audio_export::AudioFormat::parse(&settings.export_format)?;
    if !settings.poll_interval.is_finite()
        || !(0.1..=60.0).contains(&settings.poll_interval)
        || !settings.timeout_minutes.is_finite()
        || !(1.0..=600.0).contains(&settings.timeout_minutes)
    {
        return Err(message("Invalid timeout or poll interval"));
    }
    if !["standard", "xl"].contains(&settings.dit.as_str()) {
        return Err(message("Unknown synthesis model"));
    }
    for path in [
        &settings.models_dir,
        &settings.songs_dir,
        &settings.media_dir,
    ] {
        if !std::path::Path::new(path).is_absolute() {
            return Err(message("Select an absolute data folder"));
        }
    }
    Ok(())
}
