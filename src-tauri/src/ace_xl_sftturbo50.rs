//! ACE-Step 1.5 XL-SFTTURBO50 (`acestep-v15-xl-sftturbo50`) generation settings.
//!
//! Dedicated to GitHub #277 / #258. Shared ACE transport (#268) and
//! editor/request/DB/catalog (#287) consume this module through the integration
//! patch under `.cache/issue-258/277`.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Catalog family id. Standard SFTTURBO50 (`acestep-v15-sftturbo50`) is #270.
pub const FAMILY: &str = "acestep-v15-xl-sftturbo50";
pub const PROVIDER: &str = "ace-step";
/// Published GGUF files for this family on the pinned Serveurperso revision.
pub const PRECISIONS: &[&str] = &["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"];
pub const FILES: &[&str] = &[
    "acestep-v15-xl-sftturbo50-BF16.gguf",
    "acestep-v15-xl-sftturbo50-Q4_K_M.gguf",
    "acestep-v15-xl-sftturbo50-Q5_K_M.gguf",
    "acestep-v15-xl-sftturbo50-Q6_K.gguf",
    "acestep-v15-xl-sftturbo50-Q8_0.gguf",
];

/// Hugging Face GGUF pin used by `models/catalog.json`.
pub const WEIGHTS_REVISION: &str = "666ac70204440867d8c01ba4b119cc79c95b370a";
/// Pinned acestep.cpp source for macOS/Linux desktop builds.
pub const ENGINE_SOURCE_REVISION: &str = "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253";
pub const ENGINE_WINDOWS_SOURCE_REVISION: &str = "6013134c136d9fb4e970cf690e76925be9553da0";
pub const ENGINE_LABEL: &str = "b7ba6d9-sandbox2-steps200";
pub const MAX_INFERENCE_STEPS: u32 = 200;

/// GGUF metadata reports `turbo=yes` for this XL SFT/Turbo merge.
pub const IS_TURBO: bool = true;
pub const DEFAULT_INFERENCE_STEPS: u32 = 8;
pub const CATALOG_RECOMMENDED_STEPS: u32 = 8;
pub const DEFAULT_GUIDANCE_SCALE: f64 = 1.0;
pub const DEFAULT_SHIFT: f64 = 3.0;
pub const DEFAULT_LM_TEMPERATURE: f64 = 0.85;
pub const DEFAULT_LM_CFG_SCALE: f64 = 2.0;
pub const DEFAULT_LM_TOP_P: f64 = 0.9;
pub const DEFAULT_LM_TOP_K: i32 = 0;
pub const DEFAULT_USE_COT_CAPTION: bool = true;
pub const APP_PEAK_CLIP: i32 = 0;
pub const APP_OUTPUT_FORMAT: &str = "wav16";
pub const MIN_DURATION: f64 = 10.0;
pub const MAX_DURATION: f64 = 600.0;
pub const MAX_EXTENDED_DURATION: f64 = 900.0;
pub const UI_LM_TEMPERATURE_MIN: f64 = 0.3;
pub const UI_LM_TEMPERATURE_MAX: f64 = 1.5;
/// Namesake of SFTTURBO50: 50 DiT steps instead of the turbo auto of 8.
pub const NON_DEFAULT_INFERENCE_STEPS: u32 = 50;

/// True for the XL 3.5B SFTTURBO50 weights, never for the 2B family.
pub fn matches(synthesis: &str) -> bool {
    let name = file_name(synthesis);
    name.starts_with("acestep-v15-xl-sftturbo50-") && name.ends_with(".gguf")
}

pub fn precision(synthesis: &str) -> Option<&'static str> {
    let name = file_name(synthesis)
        .strip_prefix("acestep-v15-xl-sftturbo50-")?
        .strip_suffix(".gguf")?;
    PRECISIONS.iter().copied().find(|item| *item == name)
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// LM compose runs for text-to-music. Cover/lego reuse existing codes or audio.
pub fn lm_applies(task_type: Option<&str>) -> bool {
    !matches!(
        task_type.unwrap_or("text2music"),
        "cover" | "cover-nofsq" | "lego"
    )
}

/// Editor/request values. Zero or omitted DiT fields mean runner auto-detect.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Requested {
    pub inference_steps: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guidance_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lm_temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lm_cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lm_top_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lm_top_k: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_cot_caption: Option<bool>,
    pub duration: f64,
    pub bpm: u32,
    pub seed: i64,
}

/// Values the pinned ace-server actually executes after auto-detect.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Effective {
    pub inference_steps: u32,
    pub guidance_scale: f64,
    pub shift: f64,
    pub lm_temperature: f64,
    pub lm_cfg_scale: f64,
    pub lm_top_p: f64,
    pub lm_top_k: i32,
    pub use_cot_caption: bool,
    pub peak_clip: i32,
    pub output_format: &'static str,
}

pub fn defaults() -> Effective {
    Effective {
        inference_steps: DEFAULT_INFERENCE_STEPS,
        guidance_scale: DEFAULT_GUIDANCE_SCALE,
        shift: DEFAULT_SHIFT,
        lm_temperature: DEFAULT_LM_TEMPERATURE,
        lm_cfg_scale: DEFAULT_LM_CFG_SCALE,
        lm_top_p: DEFAULT_LM_TOP_P,
        lm_top_k: DEFAULT_LM_TOP_K,
        use_cot_caption: DEFAULT_USE_COT_CAPTION,
        peak_clip: APP_PEAK_CLIP,
        output_format: APP_OUTPUT_FORMAT,
    }
}

pub fn effective_steps(requested: Option<u64>) -> u32 {
    match requested.filter(|steps| *steps > 0) {
        Some(steps) => steps.min(u64::from(MAX_INFERENCE_STEPS)) as u32,
        None => DEFAULT_INFERENCE_STEPS,
    }
}

impl Requested {
    pub fn from_params(params: &Value) -> Self {
        let ace = params.get("ace").cloned().unwrap_or(Value::Null);
        Self {
            inference_steps: params["inference_steps"].as_u64().unwrap_or(0) as u32,
            guidance_scale: params["guidance_scale"]
                .as_f64()
                .or_else(|| ace["guidance_scale"].as_f64()),
            shift: params["shift"].as_f64().or_else(|| ace["shift"].as_f64()),
            lm_temperature: params["lm_temperature"].as_f64(),
            lm_cfg_scale: params["lm_cfg_scale"]
                .as_f64()
                .or_else(|| ace["lm_cfg_scale"].as_f64()),
            lm_top_p: params["lm_top_p"]
                .as_f64()
                .or_else(|| ace["lm_top_p"].as_f64()),
            lm_top_k: params["lm_top_k"]
                .as_i64()
                .or_else(|| ace["lm_top_k"].as_i64())
                .map(|n| n as i32),
            use_cot_caption: params["use_cot_caption"].as_bool(),
            duration: params["duration"].as_f64().unwrap_or(0.0),
            bpm: params["bpm"].as_u64().unwrap_or(0) as u32,
            seed: params["seed"].as_i64().unwrap_or(-1),
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.inference_steps > MAX_INFERENCE_STEPS {
            return Err("ace_xl_sftturbo50_invalid_steps".into());
        }
        if self
            .guidance_scale
            .is_some_and(|n| !n.is_finite() || !(0.0..=15.0).contains(&n))
        {
            return Err("ace_xl_sftturbo50_invalid_guidance".into());
        }
        if self
            .shift
            .is_some_and(|n| !n.is_finite() || !(0.0..=5.0).contains(&n))
        {
            return Err("ace_xl_sftturbo50_invalid_shift".into());
        }
        if self
            .lm_temperature
            .is_some_and(|n| !n.is_finite() || !(0.0..=3.0).contains(&n))
        {
            return Err("ace_xl_sftturbo50_invalid_lm_temperature".into());
        }
        if self
            .lm_cfg_scale
            .is_some_and(|n| !n.is_finite() || !(0.0..=10.0).contains(&n))
        {
            return Err("ace_xl_sftturbo50_invalid_lm_cfg".into());
        }
        if self
            .lm_top_p
            .is_some_and(|n| !n.is_finite() || n <= 0.0 || n > 1.0)
        {
            return Err("ace_xl_sftturbo50_invalid_lm_top_p".into());
        }
        if self.lm_top_k.is_some_and(|n| n < 0) {
            return Err("ace_xl_sftturbo50_invalid_lm_top_k".into());
        }
        if self.bpm > 300 {
            return Err("ace_xl_sftturbo50_invalid_bpm".into());
        }
        if self.seed < -1 {
            return Err("ace_xl_sftturbo50_invalid_seed".into());
        }
        Ok(())
    }

    pub fn effective(&self) -> Effective {
        let defaults = defaults();
        Effective {
            inference_steps: effective_steps(Some(u64::from(self.inference_steps))),
            guidance_scale: positive(self.guidance_scale).unwrap_or(defaults.guidance_scale),
            shift: positive(self.shift).unwrap_or(defaults.shift),
            lm_temperature: self.lm_temperature.unwrap_or(defaults.lm_temperature),
            lm_cfg_scale: positive(self.lm_cfg_scale).unwrap_or(defaults.lm_cfg_scale),
            lm_top_p: positive(self.lm_top_p).unwrap_or(defaults.lm_top_p),
            lm_top_k: self.lm_top_k.unwrap_or(defaults.lm_top_k),
            use_cot_caption: self.use_cot_caption.unwrap_or(defaults.use_cot_caption),
            peak_clip: defaults.peak_clip,
            output_format: defaults.output_format,
        }
    }
}

fn positive(value: Option<f64>) -> Option<f64> {
    value.filter(|n| *n > 0.0)
}

/// Snapshot effective DiT/LM values onto a stored job without dropping history.
pub fn persist_effective(params: &mut Value) {
    let effective = Requested::from_params(params).effective();
    params["inference_steps"] = json!(effective.inference_steps);
    params["guidance_scale"] = json!(effective.guidance_scale);
    params["shift"] = json!(effective.shift);
    if params
        .get("lm_temperature")
        .and_then(Value::as_f64)
        .is_none()
    {
        params["lm_temperature"] = json!(effective.lm_temperature);
    }
    if params.get("lm_cfg_scale").and_then(Value::as_f64).is_none() {
        params["lm_cfg_scale"] = json!(effective.lm_cfg_scale);
    }
    params["use_cot_caption"] = json!(effective.use_cot_caption);
}

/// JSON the pinned ace-server should receive for text-to-music.
pub fn runner_payload(params: &Value, lm_model: &str, synth_model: &str) -> Result<Value, String> {
    if !matches(synth_model) {
        return Err("ace_xl_sftturbo50_unknown_weights".into());
    }
    let requested = Requested::from_params(params);
    requested.validate()?;
    let effective = requested.effective();
    let mut payload = json!({
        "caption": params["caption"].as_str().unwrap_or(""),
        "inference_steps": effective.inference_steps,
        "guidance_scale": effective.guidance_scale,
        "shift": effective.shift,
        "lm_temperature": effective.lm_temperature,
        "lm_cfg_scale": effective.lm_cfg_scale,
        "lm_top_p": effective.lm_top_p,
        "lm_top_k": effective.lm_top_k,
        "use_cot_caption": effective.use_cot_caption,
        "peak_clip": effective.peak_clip,
        "output_format": effective.output_format,
        "lm_model": lm_model,
        "synth_model": synth_model,
        "task_type": "text2music",
        "solver": "euler",
    });
    for field in [
        "lyrics",
        "bpm",
        "duration",
        "keyscale",
        "timesignature",
        "vocal_language",
        "seed",
        "audio_codes",
    ] {
        if let Some(value) = params
            .get(field)
            .filter(|value| !value.is_null() && value.as_str() != Some(""))
        {
            payload[field] = value.clone();
        }
    }
    if let Some(seed) = payload["seed"].as_u64() {
        payload["lm_seed"] = json!(seed as u32);
    }
    Ok(payload)
}

/// Cover/close remix reuses source audio and skips optional LM planning.
pub fn remix_payload(params: &Value, synth_model: &str, close: bool) -> Result<Value, String> {
    if !matches(synth_model) {
        return Err("ace_xl_sftturbo50_unknown_weights".into());
    }
    let requested = Requested::from_params(params);
    requested.validate()?;
    let effective = requested.effective();
    Ok(json!({
        "task_type": if close { "cover-nofsq" } else { "cover" },
        "caption": params["caption"],
        "lyrics": params["lyrics"],
        "vocal_language": params["vocal_language"],
        "seed": params["seed"],
        "synth_model": synth_model,
        "inference_steps": effective.inference_steps,
        "guidance_scale": effective.guidance_scale,
        "shift": effective.shift,
        "audio_cover_strength": if close { 0.4 } else { 0.2 },
        "output_format": effective.output_format,
        "peak_clip": effective.peak_clip,
    }))
}

/// Non-default editor values used by the transport regression (50 DiT steps).
pub fn non_default_regression() -> Requested {
    Requested {
        inference_steps: NON_DEFAULT_INFERENCE_STEPS,
        guidance_scale: Some(1.4),
        shift: Some(2.5),
        lm_temperature: Some(0.65),
        lm_cfg_scale: Some(2.5),
        duration: 30.0,
        seed: 42,
        use_cot_caption: Some(false),
        ..Requested::default()
    }
}
