//! ACE-Step 1.5 TURBO-CONTINUOUS (`acestep-v15-turbo-continuous`) generation settings.
//!
//! Dedicated to GitHub #272 / #258. Shared ACE transport (#268) and
//! editor/request/DB/catalog (#287) consume this module through the integration
//! patch under `.cache/issue-258/272`.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Catalog family id. Other turbo families (turbo, shift1, shift3) have their own issues.
pub const FAMILY: &str = "acestep-v15-turbo-continuous";
pub const PROVIDER: &str = "ace-step";
/// Published GGUF files for this family on the pinned Serveurperso revision.
pub const PRECISIONS: &[&str] = &["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"];
pub const FILES: &[&str] = &[
    "acestep-v15-turbo-continuous-BF16.gguf",
    "acestep-v15-turbo-continuous-Q4_K_M.gguf",
    "acestep-v15-turbo-continuous-Q5_K_M.gguf",
    "acestep-v15-turbo-continuous-Q6_K.gguf",
    "acestep-v15-turbo-continuous-Q8_0.gguf",
];

/// Hugging Face GGUF pin used by `models/catalog.json`.
pub const WEIGHTS_REVISION: &str = "666ac70204440867d8c01ba4b119cc79c95b370a";
/// Pinned acestep.cpp source for macOS/Linux desktop builds.
pub const ENGINE_SOURCE_REVISION: &str = "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253";
pub const ENGINE_WINDOWS_SOURCE_REVISION: &str = "6013134c136d9fb4e970cf690e76925be9553da0";
pub const ENGINE_LABEL: &str = "b7ba6d9-sandbox2-steps200";
pub const MAX_INFERENCE_STEPS: u32 = 200;

/// GGUF / ace-server metadata reports `is_turbo` for every precision of this family.
pub const IS_TURBO: bool = true;
pub const DEFAULT_INFERENCE_STEPS: u32 = 8;
pub const DEFAULT_GUIDANCE_SCALE: f64 = 1.0;
/// Runner auto-shift when the field is omitted. The continuous checkpoint covers
/// shift 1–5 internally, so this family does not send `shift`.
pub const ENGINE_AUTO_SHIFT: f64 = 3.0;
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
pub const EXPERT_ONLY: bool = true;
pub const OPTIONAL_LM_FAMILIES: &[&str] = &[
    "acestep-5Hz-lm-0.6B",
    "acestep-5Hz-lm-1.7B",
    "acestep-5Hz-lm-4B",
];
/// Published 8-step continuous schedule. Overrides `inference_steps` and `shift`
/// when the user supplies it. Trailing `0` is the x0 target dropped by the sampler.
pub const RECOMMENDED_CUSTOM_TIMESTEPS: &str = "0.97,0.76,0.615,0.5,0.395,0.28,0.18,0.085,0";

/// True for TURBO-CONTINUOUS weights, never for turbo / turbo-shift1 / turbo-shift3.
pub fn matches(synthesis: &str) -> bool {
    let name = file_name(synthesis);
    name.starts_with("acestep-v15-turbo-continuous-") && name.ends_with(".gguf")
}

pub fn precision(synthesis: &str) -> Option<&'static str> {
    let name = file_name(synthesis)
        .strip_prefix("acestep-v15-turbo-continuous-")?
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
    pub custom_timesteps: Option<String>,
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
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Effective {
    pub inference_steps: u32,
    pub guidance_scale: f64,
    pub custom_timesteps: Option<String>,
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
        custom_timesteps: None,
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

fn parse_custom_timesteps(schedule: &str) -> Result<Vec<f64>, String> {
    let values: Vec<f64> = schedule
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| part.parse())
        .collect::<std::result::Result<_, _>>()
        .map_err(|_| "ace_turbo_continuous_invalid_custom_timesteps".to_string())?;
    if values.len() < 2
        || values
            .iter()
            .any(|value| !value.is_finite() || !(0.0..=1.0).contains(value))
    {
        return Err("ace_turbo_continuous_invalid_custom_timesteps".into());
    }
    if values.windows(2).any(|pair| pair[1] >= pair[0]) {
        return Err("ace_turbo_continuous_invalid_custom_timesteps".into());
    }
    Ok(values)
}

impl Requested {
    pub fn from_params(params: &Value) -> Self {
        let nested = params.get("ace").cloned().unwrap_or(Value::Null);
        Self {
            inference_steps: params["inference_steps"].as_u64().unwrap_or(0) as u32,
            guidance_scale: nested["guidance_scale"]
                .as_f64()
                .or_else(|| params["guidance_scale"].as_f64()),
            custom_timesteps: nested["custom_timesteps"]
                .as_str()
                .or_else(|| params["custom_timesteps"].as_str())
                .map(str::to_owned)
                .filter(|value| !value.is_empty()),
            lm_temperature: params["lm_temperature"].as_f64(),
            lm_cfg_scale: nested["lm_cfg_scale"]
                .as_f64()
                .or_else(|| params["lm_cfg_scale"].as_f64()),
            lm_top_p: nested["lm_top_p"]
                .as_f64()
                .or_else(|| params["lm_top_p"].as_f64()),
            lm_top_k: nested["lm_top_k"]
                .as_i64()
                .or_else(|| params["lm_top_k"].as_i64())
                .map(|n| n as i32),
            use_cot_caption: params["use_cot_caption"].as_bool(),
            duration: params["duration"].as_f64().unwrap_or(0.0),
            bpm: params["bpm"].as_u64().unwrap_or(0) as u32,
            seed: params["seed"].as_i64().unwrap_or(-1),
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.inference_steps > MAX_INFERENCE_STEPS {
            return Err("ace_turbo_continuous_invalid_steps".into());
        }
        if self
            .guidance_scale
            .is_some_and(|n| !n.is_finite() || !(0.0..=15.0).contains(&n))
        {
            return Err("ace_turbo_continuous_invalid_guidance".into());
        }
        if let Some(schedule) = self
            .custom_timesteps
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            parse_custom_timesteps(schedule)?;
        }
        if self
            .lm_temperature
            .is_some_and(|n| !n.is_finite() || !(0.0..=3.0).contains(&n))
        {
            return Err("ace_turbo_continuous_invalid_lm_temperature".into());
        }
        if self
            .lm_cfg_scale
            .is_some_and(|n| !n.is_finite() || !(0.0..=10.0).contains(&n))
        {
            return Err("ace_turbo_continuous_invalid_lm_cfg".into());
        }
        if self
            .lm_top_p
            .is_some_and(|n| !n.is_finite() || n <= 0.0 || n > 1.0)
        {
            return Err("ace_turbo_continuous_invalid_lm_top_p".into());
        }
        if self.lm_top_k.is_some_and(|n| n < 0) {
            return Err("ace_turbo_continuous_invalid_lm_top_k".into());
        }
        if self.bpm > 300 {
            return Err("ace_turbo_continuous_invalid_bpm".into());
        }
        if self.seed < -1 {
            return Err("ace_turbo_continuous_invalid_seed".into());
        }
        Ok(())
    }

    pub fn effective(&self) -> Effective {
        let defaults = defaults();
        let custom = self
            .custom_timesteps
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        let steps = custom
            .as_deref()
            .and_then(|schedule| parse_custom_timesteps(schedule).ok())
            .map(|values| (values.len() - 1) as u32)
            .unwrap_or_else(|| effective_steps(Some(u64::from(self.inference_steps))));
        Effective {
            inference_steps: steps,
            guidance_scale: positive(self.guidance_scale).unwrap_or(defaults.guidance_scale),
            custom_timesteps: custom,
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
/// Shift stays omitted so the continuous checkpoint keeps its internal 1–5 range.
pub fn persist_effective(params: &mut Value) {
    let effective = Requested::from_params(params).effective();
    params["inference_steps"] = json!(effective.inference_steps);
    params["guidance_scale"] = json!(effective.guidance_scale);
    if let Some(schedule) = &effective.custom_timesteps {
        params["custom_timesteps"] = json!(schedule);
    }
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
    if let Some(object) = params.as_object_mut() {
        object.remove("shift");
    }
}

/// After shared ACE overlay (#268): drop `shift` and apply executed DiT values.
/// Call from `EngineClient::generate` / `remix` for this family's `synth_model`.
pub fn apply_family_runner_contract(params: &Value, request: &mut Value, synth_model: &str) {
    if !matches(synth_model) {
        return;
    }
    if let Some(object) = request.as_object_mut() {
        object.remove("shift");
    }
    let effective = Requested::from_params(params).effective();
    request["inference_steps"] = json!(effective.inference_steps);
    request["guidance_scale"] = json!(effective.guidance_scale);
    match &effective.custom_timesteps {
        Some(schedule) => request["custom_timesteps"] = json!(schedule),
        None => {
            if let Some(object) = request.as_object_mut() {
                object.remove("custom_timesteps");
            }
        }
    }
}

/// JSON the pinned ace-server should receive for text-to-music.
pub fn runner_payload(params: &Value, lm_model: &str, synth_model: &str) -> Result<Value, String> {
    if !matches(synth_model) {
        return Err("ace_turbo_continuous_unknown_weights".into());
    }
    let requested = Requested::from_params(params);
    requested.validate()?;
    let effective = requested.effective();
    let mut payload = json!({
        "caption": params["caption"].as_str().unwrap_or(""),
        "inference_steps": effective.inference_steps,
        "guidance_scale": effective.guidance_scale,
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
    if let Some(schedule) = effective.custom_timesteps {
        payload["custom_timesteps"] = json!(schedule);
    }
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

/// Non-default editor values used by the transport regression (12 steps instead of 8).
pub fn non_default_regression() -> Requested {
    Requested {
        inference_steps: 12,
        guidance_scale: Some(1.5),
        lm_temperature: Some(0.65),
        lm_cfg_scale: Some(2.5),
        duration: 30.0,
        seed: 42,
        use_cot_caption: Some(false),
        ..Requested::default()
    }
}
