//! Stable Audio 3 Medium request contract for GitHub #282.
//!
//! Family launcher code stays in `stable_audio`. This module owns Medium's
//! duration, seed, steps, guidance and audio-input defaults so old jobs keep
//! the pinned audio.cpp 0.9.5 autos.

use crate::error::{message, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::Path;

pub const FAMILY: &str = "stable-audio-3-medium";
pub const PROVIDER: &str = "stable-audio-3";
pub const RUNTIME_NAME: &str = "audio.cpp 0.9.5";
pub const RUNTIME_REVISION: &str = "61c7838baf1f7f34769b5b7bd369c0d78edf9535";
pub const CHECKPOINT_REVISION: &str = "d4d3579395a8ac0df4ab13b5b1d7138ce7290f81";
pub const GGUF_REVISION: &str = "33120a4cfdf0d56786db934a03a093d4675de938";
pub const MODEL_SPEC_FAMILY: &str = "stable_audio";

pub const SYNTHESIS_NATIVE: &str = "stable-audio-3-medium";
pub const SYNTHESIS_Q8: &str = "stable-audio-3-medium-q8_0";
pub const SYNTHESIS_F16: &str = "stable-audio-3-medium-f16";
pub const PRECISIONS: &[&str] = &["Safetensors", "Q8_0", "F16"];

pub const MIN_DURATION_SEC: f64 = 5.0;
pub const MAX_DURATION_SEC: f64 = 380.0;
pub const DEFAULT_DURATION_SEC: f64 = 120.0;
pub const MAX_SEED: u32 = 2_147_483_647;
pub const DEFAULT_INFERENCE_STEPS: u32 = 8;
pub const MIN_INFERENCE_STEPS: u32 = 1;
pub const MAX_INFERENCE_STEPS: u32 = crate::generation_limits::MAX_INFERENCE_STEPS;
pub const DEFAULT_GUIDANCE_SCALE: f64 = 1.0;
pub const DEFAULT_APG_SCALE: f64 = 1.0;
pub const MIN_GUIDANCE: f64 = 0.0;
pub const MAX_GUIDANCE: f64 = 20.0;
pub const DEFAULT_SAMPLER_MODE: &str = "pingpong";
pub const SAMPLER_MODES: &[&str] = &["pingpong", "euler"];
pub const DEFAULT_AUDIO_INPUT_KIND: &str = "init_audio";
pub const AUDIO_INPUT_KINDS: &[&str] = &["init_audio", "inpaint_audio"];
pub const DEFAULT_INIT_NOISE_LEVEL: f64 = 1.0;
pub const DEFAULT_DURATION_PADDING_SEC: f64 = 6.0;
pub const DEFAULT_TRUNCATE_OUTPUT: bool = true;
pub const DEFAULT_CHUNKED_DECODE: bool = true;
pub const SESSION_MEM_SAVER: bool = true;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ParameterType {
    Integer,
    Float,
    Boolean,
    Enum,
    String,
    Path,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UiPlacement {
    Direct,
    Advanced,
    Session,
    Unsupported,
}

#[derive(Debug, Clone, Serialize)]
pub struct MediumParameter {
    pub id: &'static str,
    pub kind: ParameterType,
    pub units: &'static str,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub default: &'static str,
    pub ui: UiPlacement,
    pub runner_flag: &'static str,
    pub depends_on: &'static [&'static str],
}

#[derive(Debug, Clone, Serialize)]
pub struct MediumProfile {
    pub family: &'static str,
    pub runtime_name: &'static str,
    pub runtime_revision: &'static str,
    pub checkpoint_revision: &'static str,
    pub gguf_revision: &'static str,
    pub precisions: &'static [&'static str],
    pub synthesis: &'static [&'static str],
    pub parameters: &'static [MediumParameter],
}

const PARAMETERS: &[MediumParameter] = &[
    MediumParameter {
        id: "duration",
        kind: ParameterType::Float,
        units: "seconds",
        min: Some(MIN_DURATION_SEC),
        max: Some(MAX_DURATION_SEC),
        default: "120",
        ui: UiPlacement::Direct,
        runner_flag: "duration_sec",
        depends_on: &[],
    },
    MediumParameter {
        id: "seed",
        kind: ParameterType::Integer,
        units: "rng",
        min: Some(0.0),
        max: Some(MAX_SEED as f64),
        default: "-1",
        ui: UiPlacement::Direct,
        runner_flag: "--seed",
        depends_on: &[],
    },
    MediumParameter {
        id: "inference_steps",
        kind: ParameterType::Integer,
        units: "diffusion steps",
        min: Some(MIN_INFERENCE_STEPS as f64),
        max: Some(MAX_INFERENCE_STEPS as f64),
        default: "8",
        ui: UiPlacement::Advanced,
        runner_flag: "num_inference_steps",
        depends_on: &[],
    },
    MediumParameter {
        id: "guidance_scale",
        kind: ParameterType::Float,
        units: "CFG",
        min: Some(MIN_GUIDANCE),
        max: Some(MAX_GUIDANCE),
        default: "1",
        ui: UiPlacement::Advanced,
        runner_flag: "guidance_scale",
        depends_on: &["apg_scale"],
    },
    MediumParameter {
        id: "apg_scale",
        kind: ParameterType::Float,
        units: "APG",
        min: Some(MIN_GUIDANCE),
        max: Some(MAX_GUIDANCE),
        default: "1",
        ui: UiPlacement::Advanced,
        runner_flag: "apg_scale",
        depends_on: &["guidance_scale"],
    },
    MediumParameter {
        id: "sampler_mode",
        kind: ParameterType::Enum,
        units: "",
        min: None,
        max: None,
        default: DEFAULT_SAMPLER_MODE,
        ui: UiPlacement::Advanced,
        runner_flag: "sampler_mode",
        depends_on: &[],
    },
    MediumParameter {
        id: "audio_input",
        kind: ParameterType::Path,
        units: "WAV path",
        min: None,
        max: None,
        default: "",
        ui: UiPlacement::Unsupported,
        runner_flag: "--audio",
        depends_on: &["audio_input_kind", "init_noise_level"],
    },
    MediumParameter {
        id: "audio_input_kind",
        kind: ParameterType::Enum,
        units: "",
        min: None,
        max: None,
        default: DEFAULT_AUDIO_INPUT_KIND,
        ui: UiPlacement::Unsupported,
        runner_flag: "audio_input_kind",
        depends_on: &["audio_input"],
    },
    MediumParameter {
        id: "init_noise_level",
        kind: ParameterType::Float,
        units: "strength [0,1]",
        min: Some(0.0),
        max: Some(1.0),
        default: "1",
        ui: UiPlacement::Unsupported,
        runner_flag: "init_noise_level",
        depends_on: &["audio_input"],
    },
];

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct MediumOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guidance_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub apg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub negative_prompt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_input: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_input_kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub init_noise_level: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inpaint_mask_start_sec: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inpaint_mask_end_sec: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct EffectiveRequest {
    pub duration_sec: f64,
    pub seed: u64,
    pub inference_steps: u32,
    pub guidance_scale: f64,
    pub apg_scale: f64,
    pub sampler_mode: String,
    pub negative_prompt: Option<String>,
    pub audio_input: Option<String>,
    pub audio_input_kind: Option<String>,
    pub init_noise_level: Option<f64>,
    pub inpaint_mask_start_sec: Option<String>,
    pub inpaint_mask_end_sec: Option<String>,
}

pub fn profile() -> MediumProfile {
    MediumProfile {
        family: FAMILY,
        runtime_name: RUNTIME_NAME,
        runtime_revision: RUNTIME_REVISION,
        checkpoint_revision: CHECKPOINT_REVISION,
        gguf_revision: GGUF_REVISION,
        precisions: PRECISIONS,
        synthesis: &[SYNTHESIS_NATIVE, SYNTHESIS_Q8, SYNTHESIS_F16],
        parameters: PARAMETERS,
    }
}

pub fn matches(synthesis: &str) -> bool {
    let name = synthesis.rsplit(['/', '\\']).next().unwrap_or(synthesis);
    name == SYNTHESIS_NATIVE || name == SYNTHESIS_Q8 || name == SYNTHESIS_F16
}

pub fn matches_family(family: &str) -> bool {
    family == FAMILY
}

fn merged_source(params: &Value) -> Value {
    let mut merged = params.clone();
    if let Some(object) = params
        .get("stable_audio")
        .and_then(Value::as_object)
        .cloned()
    {
        if let Some(target) = merged.as_object_mut() {
            for (key, value) in object {
                target.insert(key.clone(), value.clone());
            }
        }
    }
    merged
}

fn optional_text(source: &Value, field: &str) -> Option<String> {
    source
        .get(field)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

/// Resolve the values the pinned Medium runner will use, including legacy autos.
pub fn effective(params: &Value) -> Result<EffectiveRequest> {
    let source = merged_source(params);
    if let Some(options) = params.get("stable_audio") {
        MediumOptions::deserialize(options)
            .map_err(|_| message("stable_audio_medium_invalid_options"))?;
    }

    let duration_sec = crate::audio_facts::requested_duration(&source)
        .filter(|seconds| (MIN_DURATION_SEC..=MAX_DURATION_SEC).contains(seconds))
        .ok_or_else(|| message("stable_audio_medium_invalid_duration"))?;
    let seed = source["seed"]
        .as_u64()
        .filter(|seed| *seed <= u64::from(MAX_SEED))
        .ok_or_else(|| message("stable_audio_medium_invalid_seed"))?;
    let inference_steps = match source["inference_steps"].as_u64() {
        Some(0) | None => DEFAULT_INFERENCE_STEPS,
        Some(steps)
            if (u64::from(MIN_INFERENCE_STEPS)..=u64::from(MAX_INFERENCE_STEPS))
                .contains(&steps) =>
        {
            steps as u32
        }
        _ => return Err(message("stable_audio_medium_invalid_steps")),
    };
    let guidance_scale = match source.get("guidance_scale").and_then(Value::as_f64) {
        None => DEFAULT_GUIDANCE_SCALE,
        Some(value) if value.is_finite() && (MIN_GUIDANCE..=MAX_GUIDANCE).contains(&value) => value,
        _ => return Err(message("stable_audio_medium_invalid_guidance")),
    };
    let apg_scale = match source.get("apg_scale").and_then(Value::as_f64) {
        None => DEFAULT_APG_SCALE,
        Some(value) if value.is_finite() && (MIN_GUIDANCE..=MAX_GUIDANCE).contains(&value) => value,
        _ => return Err(message("stable_audio_medium_invalid_apg")),
    };
    let sampler_mode = match optional_text(&source, "sampler_mode") {
        None => DEFAULT_SAMPLER_MODE.to_string(),
        Some(mode) if SAMPLER_MODES.contains(&mode.as_str()) => mode,
        Some(_) => return Err(message("stable_audio_medium_invalid_sampler")),
    };
    let negative_prompt = optional_text(&source, "negative_prompt");
    if negative_prompt
        .as_deref()
        .is_some_and(|text| text.contains('\0'))
    {
        return Err(message("stable_audio_medium_invalid_negative_prompt"));
    }

    let audio_input =
        optional_text(&source, "audio_input").or_else(|| optional_text(&source, "reference_audio"));
    let audio_input_kind = match optional_text(&source, "audio_input_kind") {
        None if audio_input.is_none() => None,
        None => Some(DEFAULT_AUDIO_INPUT_KIND.to_string()),
        Some(kind) if AUDIO_INPUT_KINDS.contains(&kind.as_str()) => Some(kind),
        Some(_) => return Err(message("stable_audio_medium_invalid_audio_kind")),
    };
    if audio_input_kind.is_some() && audio_input.is_none() {
        return Err(message("stable_audio_medium_audio_required"));
    }
    let init_noise_level = match source.get("init_noise_level").and_then(Value::as_f64) {
        None if audio_input.is_none() => None,
        None => Some(DEFAULT_INIT_NOISE_LEVEL),
        Some(value)
            if audio_input.is_some() && value.is_finite() && (0.0..=1.0).contains(&value) =>
        {
            Some(value)
        }
        _ => return Err(message("stable_audio_medium_invalid_init_noise")),
    };
    let inpaint_mask_start_sec = optional_text(&source, "inpaint_mask_start_sec");
    let inpaint_mask_end_sec = optional_text(&source, "inpaint_mask_end_sec");
    if audio_input_kind.as_deref() == Some("inpaint_audio")
        && (inpaint_mask_start_sec.is_none() || inpaint_mask_end_sec.is_none())
    {
        return Err(message("stable_audio_medium_inpaint_mask_required"));
    }
    if audio_input_kind.as_deref() != Some("inpaint_audio")
        && (inpaint_mask_start_sec.is_some() || inpaint_mask_end_sec.is_some())
    {
        return Err(message("stable_audio_medium_inpaint_requires_kind"));
    }

    Ok(EffectiveRequest {
        duration_sec,
        seed,
        inference_steps,
        guidance_scale,
        apg_scale,
        sampler_mode,
        negative_prompt,
        audio_input,
        audio_input_kind,
        init_noise_level,
        inpaint_mask_start_sec,
        inpaint_mask_end_sec,
    })
}

fn option_pair(name: &str, value: impl ToString) -> [String; 2] {
    [
        "--request-option".into(),
        format!("{name}={}", value.to_string()),
    ]
}

/// `--request-option` pairs the Medium launcher must forward.
pub fn request_options(effective: &EffectiveRequest) -> Vec<String> {
    let mut args = Vec::new();
    args.extend(option_pair("duration_sec", effective.duration_sec));
    args.extend(option_pair(
        "num_inference_steps",
        effective.inference_steps,
    ));
    args.extend(option_pair("guidance_scale", effective.guidance_scale));
    args.extend(option_pair("apg_scale", effective.apg_scale));
    args.extend(option_pair("sampler_mode", &effective.sampler_mode));
    if let Some(prompt) = &effective.negative_prompt {
        args.extend(option_pair("negative_prompt", prompt));
    }
    if let Some(kind) = &effective.audio_input_kind {
        args.extend(option_pair("audio_input_kind", kind));
    }
    if let Some(noise) = effective.init_noise_level {
        args.extend(option_pair("init_noise_level", noise));
    }
    if let Some(start) = &effective.inpaint_mask_start_sec {
        args.extend(option_pair("inpaint_mask_start_sec", start));
    }
    if let Some(end) = &effective.inpaint_mask_end_sec {
        args.extend(option_pair("inpaint_mask_end_sec", end));
    }
    args
}

fn music_prompt(params: &Value) -> Result<String> {
    let prompt = params["caption"]
        .as_str()
        .filter(|prompt| !prompt.trim().is_empty() && !prompt.contains('\0'))
        .ok_or_else(|| message("stable_audio_medium_invalid_prompt"))?;
    Ok(crate::model_conditioning::saved(params)
        .map(str::to_owned)
        .unwrap_or_else(|| crate::model_conditioning::stable_audio_text(prompt, false)))
}

/// Full audiocpp_cli argv Medium should send after family wiring.
pub fn cli_arguments(
    model: &Path,
    spec: &Path,
    backend: &str,
    params: &Value,
) -> Result<Vec<String>> {
    let resolved = effective(params)?;
    let mut args = vec![
        "--task".into(),
        "gen".into(),
        "--family".into(),
        MODEL_SPEC_FAMILY.into(),
        "--backend".into(),
        backend.into(),
        "--model".into(),
        model.to_string_lossy().into(),
        "--model-spec-override".into(),
        spec.to_string_lossy().into(),
        "--text".into(),
        music_prompt(params)?,
    ];
    args.extend(request_options(&resolved));
    args.extend([
        "--session-option".into(),
        format!("stable_audio.mem_saver={SESSION_MEM_SAVER}"),
        "--seed".into(),
        resolved.seed.to_string(),
    ]);
    if let Some(audio) = &resolved.audio_input {
        args.extend(["--audio".into(), audio.clone()]);
    }
    Ok(args)
}

/// Snapshot stored with the job so a repeat restores the same runner values.
pub fn stored_params(params: &Value) -> Result<Value> {
    let resolved = effective(params)?;
    Ok(json!({
        "duration": resolved.duration_sec,
        "seed": resolved.seed,
        "inference_steps": resolved.inference_steps,
        "guidance_scale": resolved.guidance_scale,
        "apg_scale": resolved.apg_scale,
        "sampler_mode": resolved.sampler_mode,
        "negative_prompt": resolved.negative_prompt,
        "audio_input": resolved.audio_input,
        "audio_input_kind": resolved.audio_input_kind,
        "init_noise_level": resolved.init_noise_level,
        "inpaint_mask_start_sec": resolved.inpaint_mask_start_sec,
        "inpaint_mask_end_sec": resolved.inpaint_mask_end_sec,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profile_covers_every_pinned_medium_precision() {
        let profile = profile();
        assert_eq!(profile.family, FAMILY);
        assert_eq!(profile.runtime_revision, RUNTIME_REVISION);
        assert_eq!(profile.checkpoint_revision, CHECKPOINT_REVISION);
        assert_eq!(
            profile.synthesis,
            [SYNTHESIS_NATIVE, SYNTHESIS_Q8, SYNTHESIS_F16]
        );
        assert!(matches(SYNTHESIS_NATIVE));
        assert!(matches(SYNTHESIS_Q8));
        assert!(matches("models/stable-audio-3-medium-f16"));
        assert!(!matches("stable-audio-3-small-music"));
        assert!(!matches("stable-audio-3-small-sfx-q8_0"));
        assert!(matches_family(FAMILY));
    }

    #[test]
    fn omitted_steps_and_guidance_keep_the_pinned_runner_autos() {
        let resolved = effective(&json!({
            "caption": "warm strings",
            "duration": 12.5,
            "seed": 42
        }))
        .unwrap();
        assert_eq!(resolved.inference_steps, 8);
        assert_eq!(resolved.guidance_scale, 1.0);
        assert_eq!(resolved.apg_scale, 1.0);
        assert_eq!(resolved.sampler_mode, "pingpong");
        assert!(resolved.audio_input.is_none());
    }

    #[test]
    fn rejects_duration_outside_the_medium_window_including_extended_900s() {
        let base = json!({"caption": "piano", "seed": 1, "duration": 380});
        assert!(effective(&base).is_ok());
        let mut over = base.clone();
        over["duration"] = json!(380.01);
        assert!(effective(&over).is_err());
        over["duration"] = json!(4.99);
        assert!(effective(&over).is_err());
        over["duration"] = json!(900);
        assert!(effective(&over).is_err());
        over["duration"] = json!(5);
        assert!(effective(&over).is_ok());
    }
}
