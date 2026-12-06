//! Stable Audio 3 Small SFX generation contract for GitHub #292 / #258.
//!
//! Unique to this family: 5–10 s clips, raw SFX prompts (no Music prefix),
//! Q8_0/F16 GGUF, `sfx` / prompt_generation only. Shared Stable Audio
//! transport belongs to #281; shared editor/request/catalog/DB to #287.
//! This module is the SFX source of truth until those issues wire it in.

use serde_json::{json, Value};
use std::path::Path;

pub const FAMILY: &str = "stable-audio-3-small-sfx";
pub const PROVIDER: &str = "stable-audio-3";
pub const AUDIO_TASK: &str = "sfx";
pub const AUDIO_CAPABILITY: &str = "prompt_generation";
pub const SESSION_MODE: &str = "offline";

pub const PINNED_RUNTIME_NAME: &str = "audio.cpp 0.9.5";
pub const PINNED_RUNTIME_REVISION: &str = "61c7838baf1f7f34769b5b7bd369c0d78edf9535";
pub const PINNED_RUNTIME_SOURCE: &str =
    "https://github.com/0xShug0/audio.cpp/tree/61c7838baf1f7f34769b5b7bd369c0d78edf9535";
pub const PINNED_CHECKPOINT_REVISION: &str = "05ca3857881c94a2b84026b1111c537d78f5f9f0";
pub const PINNED_GGUF_REVISION: &str = "33120a4cfdf0d56786db934a03a093d4675de938";
pub const PINNED_SPEC: &str = "model_specs/stable_audio.json";

pub const PRECISIONS: &[&str] = &["Q8_0", "F16"];
pub const FILES: &[&str] = &[
    "stable-audio-3-small-sfx/stable-audio-3-small-sfx-q8_0.gguf",
    "stable-audio-3-small-sfx/stable-audio-3-small-sfx-f16.gguf",
];
pub const SYNTHESIS: &[&str] = &[
    "stable-audio-3-small-sfx-q8_0",
    "stable-audio-3-small-sfx-f16",
];

pub const MIN_DURATION: f64 = 5.0;
pub const MAX_DURATION: f64 = 10.0;
/// Studio model-default reset. Shared form preferences currently clamp 90 → 10.
pub const DEFAULT_DURATION: f64 = 8.0;
pub const MIN_STEPS: u32 = 1;
pub const MAX_STEPS: u32 = 200;
pub const DEFAULT_STEPS: u32 = 8;
pub const MIN_GUIDANCE: f64 = 0.0;
pub const MAX_GUIDANCE: f64 = 15.0;
pub const DEFAULT_GUIDANCE: f64 = 1.0;
pub const SAMPLER_MODES: &[&str] = &["pingpong", "euler"];
pub const DEFAULT_SAMPLER_MODE: &str = "pingpong";
pub const MAX_SEED: u32 = 2_147_483_647;
pub const DEFAULT_APG_SCALE: f64 = 1.0;
pub const DEFAULT_DURATION_PADDING_SEC: f64 = 6.0;
pub const DEFAULT_TRUNCATE_OUTPUT: bool = true;
pub const DEFAULT_CHUNKED_DECODE: bool = true;
pub const DEFAULT_BATCH_SIZE: u32 = 1;
pub const DEFAULT_MEM_SAVER: bool = true;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Requested {
    pub caption: String,
    pub duration: f64,
    pub seed: u64,
    pub inference_steps: u32,
    pub guidance_scale: Option<f64>,
    pub sampler_mode: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Effective {
    pub caption: String,
    pub duration: f64,
    pub seed: u64,
    pub inference_steps: u32,
    pub guidance_scale: f64,
    pub sampler_mode: &'static str,
    pub audio_task: &'static str,
    pub session_mode: &'static str,
    pub mem_saver: bool,
    pub apg_scale: f64,
    pub duration_padding_sec: f64,
    pub truncate_output_to_duration: bool,
    pub chunked_decode: bool,
    pub batch_size: u32,
}

/// True for Small SFX GGUF ids, never for Small Music or Medium.
pub fn matches(synthesis: &str) -> bool {
    let name = file_name(synthesis);
    name.contains("stable-audio-3-small-sfx")
}

pub fn precision(synthesis: &str) -> Option<&'static str> {
    let name = file_name(synthesis).to_ascii_lowercase();
    if name.contains("q8_0") {
        Some("Q8_0")
    } else if name.contains("f16") {
        Some("F16")
    } else {
        None
    }
}

fn file_name(synthesis: &str) -> &str {
    synthesis
        .rsplit(['/', '\\'])
        .next()
        .filter(|name| !name.is_empty())
        .unwrap_or(synthesis)
}

impl Requested {
    pub fn from_params(params: &Value) -> Self {
        let nested = params.get("stable_small_sfx").unwrap_or(params);
        Self {
            caption: text(params, "caption")
                .or_else(|| text(params, "prompt"))
                .unwrap_or_default()
                .to_string(),
            duration: params["duration"].as_f64().unwrap_or(0.0),
            seed: params["seed"].as_u64().unwrap_or(0),
            inference_steps: integer(params, &["inference_steps", "num_inference_steps"])
                .or_else(|| integer(nested, &["inference_steps", "num_inference_steps"]))
                .unwrap_or(0),
            guidance_scale: finite(params, &["cfg_scale", "guidance_scale"])
                .or_else(|| finite(nested, &["cfg_scale", "guidance_scale"])),
            sampler_mode: text(params, "sampler_mode")
                .or_else(|| text(nested, "sampler_mode"))
                .map(str::to_string),
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.caption.trim().is_empty() || self.caption.contains('\0') {
            return Err("stable_small_sfx_invalid_prompt".into());
        }
        if !self.duration.is_finite() || !(MIN_DURATION..=MAX_DURATION).contains(&self.duration) {
            return Err("stable_small_sfx_invalid_duration".into());
        }
        if self.seed > u64::from(MAX_SEED) {
            return Err("stable_small_sfx_invalid_seed".into());
        }
        if self.inference_steps != 0 && !(MIN_STEPS..=MAX_STEPS).contains(&self.inference_steps) {
            return Err("stable_small_sfx_invalid_steps".into());
        }
        if self.guidance_scale.is_some_and(|value| {
            !value.is_finite() || !(MIN_GUIDANCE..=MAX_GUIDANCE).contains(&value)
        }) {
            return Err("stable_small_sfx_invalid_guidance".into());
        }
        if self
            .sampler_mode
            .as_deref()
            .is_some_and(|mode| !SAMPLER_MODES.contains(&mode))
        {
            return Err("stable_small_sfx_invalid_sampler".into());
        }
        Ok(())
    }

    pub fn effective(&self) -> Effective {
        Effective {
            caption: self.caption.trim().replace('|', ","),
            duration: self.duration,
            seed: self.seed,
            inference_steps: if self.inference_steps == 0 {
                DEFAULT_STEPS
            } else {
                self.inference_steps
            },
            guidance_scale: self.guidance_scale.unwrap_or(DEFAULT_GUIDANCE),
            sampler_mode: match self.sampler_mode.as_deref() {
                Some("euler") => "euler",
                _ => DEFAULT_SAMPLER_MODE,
            },
            audio_task: AUDIO_TASK,
            session_mode: SESSION_MODE,
            mem_saver: DEFAULT_MEM_SAVER,
            apg_scale: DEFAULT_APG_SCALE,
            duration_padding_sec: DEFAULT_DURATION_PADDING_SEC,
            truncate_output_to_duration: DEFAULT_TRUNCATE_OUTPUT,
            chunked_decode: DEFAULT_CHUNKED_DECODE,
            batch_size: DEFAULT_BATCH_SIZE,
        }
    }
}

/// Copy effective SFX values onto stored job params (old jobs keep omitted fields filled).
pub fn persist_effective(params: &mut Value) {
    let effective = Requested::from_params(params).effective();
    params["inference_steps"] = json!(effective.inference_steps);
    params["num_inference_steps"] = json!(effective.inference_steps);
    params["cfg_scale"] = json!(effective.guidance_scale);
    params["guidance_scale"] = json!(effective.guidance_scale);
    params["sampler_mode"] = json!(effective.sampler_mode);
    params["duration"] = json!(effective.duration);
    params["seed"] = json!(effective.seed);
}

/// audio.cpp argv for Small SFX. Edit/inpaint paths are not a Studio SFX mode.
pub fn runner_arguments(
    model: impl AsRef<Path>,
    spec: impl AsRef<Path>,
    backend: &str,
    params: &Value,
) -> Result<Vec<String>, String> {
    reject_edit_mode(params)?;
    if matches!(params.get("batch_size"), Some(value) if value.as_u64() != Some(1) && !value.is_null())
    {
        return Err("stable_small_sfx_invalid_batch".into());
    }
    let requested = Requested::from_params(params);
    requested.validate()?;
    let synthesis = params
        .pointer("/model_selection/synthesis")
        .and_then(Value::as_str)
        .unwrap_or("");
    if !matches(&model.as_ref().to_string_lossy()) && !matches(synthesis) {
        return Err("stable_small_sfx_unknown_weights".into());
    }
    let effective = requested.effective();
    Ok(vec![
        "--task".into(),
        "gen".into(),
        "--family".into(),
        "stable_audio".into(),
        "--backend".into(),
        backend.into(),
        "--model".into(),
        model.as_ref().to_string_lossy().into_owned(),
        "--model-spec-override".into(),
        spec.as_ref().to_string_lossy().into_owned(),
        "--text".into(),
        effective.caption,
        "--request-option".into(),
        format!("duration_sec={}", effective.duration),
        "--request-option".into(),
        format!("num_inference_steps={}", effective.inference_steps),
        "--request-option".into(),
        format!("guidance_scale={}", effective.guidance_scale),
        "--request-option".into(),
        format!("sampler_mode={}", effective.sampler_mode),
        "--session-option".into(),
        "stable_audio.mem_saver=true".into(),
        "--seed".into(),
        effective.seed.to_string(),
    ])
}

fn reject_edit_mode(params: &Value) -> Result<(), String> {
    for field in [
        "audio_input",
        "audio_input_kind",
        "init_noise_level",
        "inpaint_mask_start_sec",
        "inpaint_mask_end_sec",
    ] {
        if params
            .get(field)
            .is_some_and(|value| !value.is_null() && value.as_str() != Some(""))
        {
            return Err("stable_small_sfx_edit_unsupported".into());
        }
    }
    Ok(())
}

/// Non-default editor values used by the runner-boundary regression.
pub fn non_default_regression() -> Requested {
    Requested {
        caption: "oncoming train, wet rails, close stereo pass".into(),
        duration: 7.0,
        seed: 42,
        inference_steps: 12,
        guidance_scale: Some(4.5),
        sampler_mode: Some("euler".into()),
    }
}

fn text<'a>(params: &'a Value, key: &str) -> Option<&'a str> {
    params
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
}

fn integer(params: &Value, keys: &[&str]) -> Option<u32> {
    keys.iter().find_map(|key| {
        params
            .get(*key)
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())
    })
}

fn finite(params: &Value, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|key| {
        params
            .get(*key)
            .and_then(Value::as_f64)
            .filter(|value| value.is_finite())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omitted_sampling_resolves_to_the_pinned_sfx_defaults() {
        let effective = Requested {
            caption: "glass shatter".into(),
            duration: 8.0,
            seed: 1,
            ..Requested::default()
        }
        .effective();
        assert_eq!(effective.inference_steps, 8);
        assert_eq!(effective.guidance_scale, 1.0);
        assert_eq!(effective.sampler_mode, "pingpong");
        assert_eq!(effective.audio_task, "sfx");
        assert_eq!(effective.session_mode, "offline");
    }
}
