use serde::{Deserialize, Serialize};
use serde_json::Value;

pub use crate::engine::yue2::options::{
    Planning as Yue2Planning, Sampling as Yue2Sampling, Yue2Options,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CpuIterationBehavior {
    #[default]
    Ask,
    #[serde(rename = "limit_30")]
    Limit30,
    Continue,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UpdateStream {
    #[default]
    Stable,
    Daily,
    Develop,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StemEngine {
    #[default]
    Pytorch,
    AudioCpp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub models_dir: String,
    pub songs_dir: String,
    /// Holds separated tracks and what Flash keeps for retakes; see `media_folder`.
    pub media_dir: String,
    pub lm_model: String,
    pub model_provider: String,
    pub synthesis_model: String,
    pub model_profiles: std::collections::BTreeMap<String, crate::catalog::Selection>,
    pub dit: String,
    pub lm_device: String,
    pub export_format: String,
    pub update_stream: UpdateStream,
    pub expert_mode: bool,
    pub generate_cover_art: bool,
    pub labs_new_lyrics: bool,
    pub labs_voices: bool,
    pub labs_older_gpus: bool,
    pub labs_flash_vulkan: bool,
    pub labs_acemusic_cpp: bool,
    /// Whether the app shows the area for training LoRAs.
    pub labs_training: bool,
    /// Whether masters may use VST 3 effects.
    pub labs_vst3: bool,
    /// Whether MCP clients may read logs and prepare problem reports.
    pub labs_debug_tools: bool,
    /// Whether the sound effects model may create 1 to 60 seconds instead of the catalog's range.
    pub labs_sound_effects: bool,
    /// Whether a song's score may be handed to the other model that reads scores.
    pub labs_rerecord: bool,
    /// Whether Flash songs offer a sheet with lyrics and chords.
    pub labs_chord_sheet: bool,
    /// Whether Flash songs offer the vocal line as sheet music.
    pub labs_lead_sheet: bool,
    pub vision_enabled: bool,
    pub cpu_iteration_behavior: CpuIterationBehavior,
    pub stem_engine: StemEngine,
    /// For Flash engines that offer the choice. Songs keep the one they were made with.
    pub flash_dit_precision: crate::flash::DitPrecision,
    /// Load the parts of a Flash engine only while they compute.
    pub flash_low_vram: bool,
    pub poll_interval: f64,
    pub timeout_minutes: f64,
    pub mode: String,
    pub vae_chunk: Option<u32>,
    pub tested_fingerprint: String,
    pub setup_complete: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            models_dir: String::new(),
            songs_dir: String::new(),
            media_dir: String::new(),
            lm_model: String::new(),
            model_provider: "ace-step".into(),
            synthesis_model: String::new(),
            model_profiles: Default::default(),
            dit: "standard".into(),
            lm_device: "auto".into(),
            export_format: "wav".into(),
            update_stream: crate::updates::bundled_stream(),
            expert_mode: false,
            generate_cover_art: false,
            labs_new_lyrics: false,
            labs_voices: false,
            labs_older_gpus: false,
            labs_flash_vulkan: false,
            labs_acemusic_cpp: false,
            labs_training: false,
            labs_vst3: false,
            labs_debug_tools: false,
            labs_sound_effects: false,
            labs_rerecord: false,
            labs_chord_sheet: false,
            labs_lead_sheet: false,
            vision_enabled: false,
            cpu_iteration_behavior: CpuIterationBehavior::Ask,
            stem_engine: StemEngine::Pytorch,
            flash_dit_precision: crate::flash::DitPrecision::preset(),
            flash_low_vram: false,
            poll_interval: 1.5,
            timeout_minutes: 30.0,
            mode: "single".into(),
            vae_chunk: None,
            tested_fingerprint: String::new(),
            setup_complete: false,
        }
    }
}

impl Settings {
    pub fn cpu_lm(&self) -> bool {
        self.lm_device == "cpu" || self.mode == "split"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GenerateRequest {
    pub model_selection: Option<crate::catalog::Selection>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_audio: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remix: Option<RemixOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lora: Option<crate::lora::LoraUse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yue2_nar_lora: Option<crate::lora::LoraUse>,
    pub prompt: String,
    pub style: String,
    pub caption: String,
    pub lyrics: String,
    pub instrumental: bool,
    pub keep_caption: bool,
    pub title: String,
    pub duration: f64,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ignore_recommended_duration: bool,
    pub bpm: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bars: Option<u32>,
    pub keyscale: String,
    pub timesignature: String,
    pub vocal_language: String,
    pub seed: i64,
    pub variants: u32,
    pub inference_steps: u32,
    pub lm_temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(flatten)]
    pub inference_options: crate::inference_options::InferenceOptions,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub yue2: Option<Yue2Options>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flash: Option<crate::flash::FlashOptions>,
    pub group_id: Option<String>,
    pub folder_id: Option<String>,
}

impl Default for GenerateRequest {
    fn default() -> Self {
        Self {
            model_selection: None,
            reference_audio: None,
            remix: None,
            lora: None,
            yue2_nar_lora: None,
            prompt: String::new(),
            style: String::new(),
            caption: String::new(),
            lyrics: String::new(),
            instrumental: true,
            keep_caption: true,
            title: String::new(),
            duration: 0.0,
            ignore_recommended_duration: false,
            bpm: 0,
            bars: None,
            keyscale: String::new(),
            timesignature: String::new(),
            vocal_language: String::new(),
            seed: -1,
            variants: 1,
            inference_steps: 0,
            lm_temperature: None,
            cfg_scale: None,
            inference_options: Default::default(),
            yue2: None,
            flash: None,
            group_id: None,
            folder_id: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemixOptions {
    pub mode: RemixMode,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_song_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extension: Option<ExtensionOptions>,
    /// Set by the backend only. A stored `null` means that no other model is known, while songs
    /// without the field were saved before origins existed.
    #[serde(skip_deserializing)]
    pub origin: Option<crate::remix_origin::RemixOrigin>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct ExtensionOptions {
    pub seconds: u32,
    pub transition: ExtensionTransition,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cut_seconds: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crossfade_ms: Option<u32>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtensionTransition {
    Auto,
    Manual,
    End,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RemixMode {
    #[serde(rename = "cover")]
    Cover,
    #[serde(rename = "cover-nofsq")]
    Close,
    #[serde(rename = "repaint")]
    Repaint,
    #[serde(rename = "extend")]
    Extend,
    #[serde(rename = "extract")]
    Extract,
    #[serde(rename = "complete")]
    Complete,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutputKind {
    #[default]
    Audio,
    Midi,
}

impl OutputKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Audio => "audio",
            Self::Midi => "midi",
        }
    }

    pub fn is_audio(&self) -> bool {
        *self == Self::Audio
    }
}

impl rusqlite::types::FromSql for OutputKind {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        match value.as_str()? {
            "audio" => Ok(Self::Audio),
            "midi" => Ok(Self::Midi),
            _ => Err(rusqlite::types::FromSqlError::InvalidType),
        }
    }
}

/// The tempo for effects that follow the beat if the app does not know the one of the song.
pub(crate) const DEFAULT_BPM: f64 = 120.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Song {
    pub id: String,
    #[serde(skip_serializing_if = "is_zero")]
    pub stem_project_count: u32,
    #[serde(skip_serializing_if = "is_zero")]
    pub stem_mix_count: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stem_status: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub renditions: Vec<crate::renditions::Rendition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub master: Option<crate::mastering::store::Master>,
    #[serde(default)]
    pub master_active: bool,
    #[serde(skip)]
    pub master_path: Option<String>,
    pub group_id: String,
    pub created_at: String,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    pub status: String,
    pub message: Option<String>,
    pub title: Option<String>,
    pub caption: String,
    pub lyrics: Option<String>,
    pub seed: i64,
    pub params: Value,
    pub result_meta: Option<Value>,
    pub engine: Option<String>,
    #[serde(default)]
    pub output_kind: OutputKind,
    pub file: Option<String>,
    /// The result file was missing when the library was imported.
    pub audio_missing: bool,
    pub favorite: bool,
    pub folder_id: Option<String>,
    pub letter: String,
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_path: Option<String>,
}

/// `Song::facts` for a song that is not loaded.
pub(crate) fn song_facts<'a>(
    result_meta: Option<&'a Value>,
    params: &'a Value,
) -> impl Iterator<Item = &'a Value> {
    result_meta.into_iter().chain([params, &params["flash"]])
}

/// The first usable tempo among facts about a song.
pub(crate) fn known_bpm<'a>(facts: impl Iterator<Item = &'a Value>) -> Option<f64> {
    const FASTEST: f64 = 300.0;
    facts
        .filter_map(|facts| facts["bpm"].as_f64())
        .find(|bpm| (1.0..=FASTEST).contains(bpm))
}

fn is_zero(value: &u32) -> bool {
    *value == 0
}

impl Song {
    pub fn audio_path(&self) -> Option<&str> {
        self.path.as_deref().filter(|_| self.output_kind.is_audio())
    }

    /// Whether the song was requested without vocals, not merely whether they are hard to hear.
    pub fn is_instrumental(&self) -> bool {
        self.params["instrumental"] == true || self.lyrics.as_deref() == Some("[Instrumental]")
    }

    /// Where facts about the song are kept: first the finished take, then what was asked for.
    pub fn facts(&self) -> impl Iterator<Item = &Value> {
        song_facts(self.result_meta.as_ref(), &self.params)
    }

    /// Quarter notes per minute, if the app knows them.
    pub fn bpm(&self) -> Option<f64> {
        known_bpm(self.facts())
    }

    /// The tempo for effects that follow the beat, 120 if the app does not know it.
    pub fn tempo(&self) -> f64 {
        self.bpm().unwrap_or(DEFAULT_BPM)
    }

    /// The version people hear and export. Everything that builds on a song uses the original.
    pub fn listening_path(&self) -> Option<&str> {
        let original = self.audio_path()?;
        self.master_path
            .as_deref()
            .filter(|_| self.master_active)
            .or(Some(original))
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SongFilter {
    pub id: String,
    pub q: String,
    pub favorites: bool,
    pub group: String,
    pub folder: String,
    /// Only finished songs with a recording.
    pub recorded: bool,
}

#[derive(Debug, Serialize)]
pub struct SongPage {
    pub songs: Vec<Song>,
    pub total: u64,
}

pub fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}
pub fn id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}
