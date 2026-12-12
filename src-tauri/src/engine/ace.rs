//! ACE-Step family transport for the pinned ace-server.
//!
//! Sibling ACE variants reuse these helpers and add their own profile
//! descriptors. They must not change the forwarding contract here.

use crate::{
    error::{message, Result},
    generation_limits::{self, MAX_INFERENCE_STEPS},
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

mod extension;
pub(crate) use extension::Extension;
#[cfg(test)]
mod extension_tests;
mod render_options;
pub(crate) use render_options::edited_duration;

pub const FAMILY_BASE: &str = "acestep-v15-base";
pub const PINNED_SOURCE: &str = "https://github.com/ServeurpersoCom/acestep.cpp";
pub const PINNED_REVISION: &str = "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253";
pub const PINNED_ENGINE_LABEL: &str = "b7ba6d9-sandbox2-steps200";

pub const ENGINE_AUTO_STEPS_BASE: u32 = 50;
pub const CATALOG_RECOMMENDED_STEPS_BASE: u32 = 80;
pub const CPU_SESSION_STEPS_CAP: u32 = 30;
pub const ENGINE_AUTO_SHIFT_BASE: f64 = 1.0;
pub const ENGINE_AUTO_GUIDANCE: f64 = 1.0;
pub const ENGINE_DEFAULT_LM_TEMPERATURE: f64 = 0.85;
pub const ENGINE_DEFAULT_LM_CFG: f64 = 2.0;
pub const ENGINE_DEFAULT_LM_TOP_P: f64 = 0.9;
pub const ENGINE_DEFAULT_USE_COT: bool = true;
pub const APP_DEFAULT_USE_COT: bool = false;

const TEXT_FIELDS: &[&str] = &[
    "caption",
    "lyrics",
    "keyscale",
    "timesignature",
    "vocal_language",
    "custom_timesteps",
    "solver",
    "dcw_mode",
    "adapter",
    "lm_mode",
];
const VALUE_FIELDS: &[&str] = &[
    "bpm",
    "duration",
    "seed",
    "lm_temperature",
    "lm_cfg_scale",
    "lm_top_p",
    "lm_top_k",
    "use_cot_caption",
    "inference_steps",
    "guidance_scale",
    "shift",
    "dcw_scaler",
    "dcw_high_scaler",
    "stork_substeps",
    "adapter_scale",
    "audio_cover_strength",
];
const NESTED_RENDER_FIELDS: &[&str] = &[
    "audio_codes",
    "cover_noise_strength",
    "repainting_start",
    "repainting_end",
    "latent_shift",
    "latent_rescale",
    "peak_clip",
    "mp3_bitrate",
    "output_format",
    "lm_seed",
    "track",
];
const SYNTH_RESTORE_FIELDS: &[&str] = &[
    "lyrics",
    "inference_steps",
    "guidance_scale",
    "shift",
    "solver",
    "stork_substeps",
    "dcw_scaler",
    "dcw_high_scaler",
    "dcw_mode",
    "custom_timesteps",
    "adapter",
    "adapter_scale",
    "latent_shift",
    "latent_rescale",
    "output_format",
    "peak_clip",
    "mp3_bitrate",
    "seed",
];

const SOLVERS: &[&str] = &["euler", "sde", "dpm3m", "stork4"];
const DCW_MODES: &[&str] = &["low", "high", "double", "pix"];
const BASE_PRECISIONS: &[&str] = &["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"];
const OPTIONAL_LM_FAMILIES: &[&str] = &[
    "acestep-5Hz-lm-0.6B",
    "acestep-5Hz-lm-1.7B",
    "acestep-5Hz-lm-4B",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ParameterType {
    Integer,
    Float,
    Boolean,
    Enum,
    String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum UiPlacement {
    Direct,
    Advanced,
    Session,
    EngineFixed,
}

#[derive(Debug, Clone, Serialize)]
pub struct AceParameter {
    pub id: &'static str,
    pub kind: ParameterType,
    pub units: &'static str,
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub default: Value,
    pub runner_auto: Option<Value>,
    pub ui: UiPlacement,
    pub runner_field: &'static str,
    pub depends_on: &'static [&'static str],
}

#[derive(Debug, Clone, Serialize)]
pub struct AceProfile {
    pub family: &'static str,
    pub turbo: bool,
    pub engine_auto_steps: u32,
    pub catalog_recommended_steps: u32,
    pub engine_auto_shift: f64,
    pub engine_auto_guidance: f64,
    pub precisions: &'static [&'static str],
    pub optional_lm_families: &'static [&'static str],
    pub lm_required_for_text2music: bool,
    pub parameters: Vec<AceParameter>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct AceOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guidance_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lm_cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lm_top_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lm_top_k: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub solver: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stork_substeps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dcw_scaler: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dcw_high_scaler: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dcw_mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_timesteps: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adapter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub adapter_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_cover_strength: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover_noise_strength: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repainting_start: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repainting_end: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lm_seed: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lm_negative_prompt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skip_lm: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio_codes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latent_shift: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latent_rescale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_format: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peak_clip: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mp3_bitrate: Option<u32>,
}

pub(crate) const TRACKS: &[&str] = &[
    "vocals",
    "backing_vocals",
    "drums",
    "bass",
    "guitar",
    "keyboard",
    "percussion",
    "strings",
    "synth",
    "fx",
    "brass",
    "woodwinds",
];

pub(crate) fn is_base_model(synthesis: &str) -> bool {
    synthesis.starts_with("acestep-v15-base-") || synthesis.starts_with("acestep-v15-xl-base-")
}

fn base_parameters() -> Vec<AceParameter> {
    vec![
        AceParameter {
            id: "inference_steps",
            kind: ParameterType::Integer,
            units: "DiT steps",
            min: Some(1.0),
            max: Some(MAX_INFERENCE_STEPS as f64),
            default: Value::from(CATALOG_RECOMMENDED_STEPS_BASE),
            runner_auto: Some(Value::from(ENGINE_AUTO_STEPS_BASE)),
            ui: UiPlacement::Advanced,
            runner_field: "inference_steps",
            depends_on: &["custom_timesteps"],
        },
        AceParameter {
            id: "guidance_scale",
            kind: ParameterType::Float,
            units: "CFG",
            min: Some(0.0),
            max: Some(20.0),
            default: Value::from(ENGINE_AUTO_GUIDANCE),
            runner_auto: Some(Value::from(0.0)),
            ui: UiPlacement::Advanced,
            runner_field: "guidance_scale",
            depends_on: &[],
        },
        AceParameter {
            id: "shift",
            kind: ParameterType::Float,
            units: "flow-matching shift",
            min: Some(0.0),
            max: Some(10.0),
            default: Value::from(ENGINE_AUTO_SHIFT_BASE),
            runner_auto: Some(Value::from(0.0)),
            ui: UiPlacement::Advanced,
            runner_field: "shift",
            depends_on: &["custom_timesteps"],
        },
        AceParameter {
            id: "lm_temperature",
            kind: ParameterType::Float,
            units: "temperature",
            min: Some(0.3),
            max: Some(1.5),
            default: Value::from(ENGINE_DEFAULT_LM_TEMPERATURE),
            runner_auto: Some(Value::from(ENGINE_DEFAULT_LM_TEMPERATURE)),
            ui: UiPlacement::Advanced,
            runner_field: "lm_temperature",
            depends_on: &[],
        },
        AceParameter {
            id: "lm_cfg_scale",
            kind: ParameterType::Float,
            units: "LM CFG",
            min: Some(0.0),
            max: Some(20.0),
            default: Value::from(ENGINE_DEFAULT_LM_CFG),
            runner_auto: Some(Value::from(ENGINE_DEFAULT_LM_CFG)),
            ui: UiPlacement::Advanced,
            runner_field: "lm_cfg_scale",
            depends_on: &[],
        },
        AceParameter {
            id: "use_cot_caption",
            kind: ParameterType::Boolean,
            units: "",
            min: None,
            max: None,
            default: Value::Bool(APP_DEFAULT_USE_COT),
            runner_auto: Some(Value::Bool(ENGINE_DEFAULT_USE_COT)),
            ui: UiPlacement::Direct,
            runner_field: "use_cot_caption",
            depends_on: &[],
        },
        AceParameter {
            id: "lm_top_p",
            kind: ParameterType::Float,
            units: "nucleus",
            min: Some(0.0),
            max: Some(1.0),
            default: Value::from(ENGINE_DEFAULT_LM_TOP_P),
            runner_auto: Some(Value::from(ENGINE_DEFAULT_LM_TOP_P)),
            ui: UiPlacement::Advanced,
            runner_field: "lm_top_p",
            depends_on: &[],
        },
        AceParameter {
            id: "lm_top_k",
            kind: ParameterType::Integer,
            units: "tokens",
            min: Some(0.0),
            max: Some(1000.0),
            default: Value::from(0),
            runner_auto: Some(Value::from(0)),
            ui: UiPlacement::Advanced,
            runner_field: "lm_top_k",
            depends_on: &[],
        },
        AceParameter {
            id: "solver",
            kind: ParameterType::Enum,
            units: "",
            min: None,
            max: None,
            default: Value::String("euler".into()),
            runner_auto: Some(Value::String("euler".into())),
            ui: UiPlacement::Advanced,
            runner_field: "solver",
            depends_on: &["stork_substeps"],
        },
        AceParameter {
            id: "stork_substeps",
            kind: ParameterType::Integer,
            units: "substeps",
            min: Some(1.0),
            max: Some(64.0),
            default: Value::from(10),
            runner_auto: Some(Value::from(10)),
            ui: UiPlacement::Advanced,
            runner_field: "stork_substeps",
            depends_on: &["solver"],
        },
        AceParameter {
            id: "dcw_scaler",
            kind: ParameterType::Float,
            units: "DCW gain",
            min: Some(0.0),
            max: Some(2.0),
            default: Value::from(0.0),
            runner_auto: Some(Value::from(0.0)),
            ui: UiPlacement::Advanced,
            runner_field: "dcw_scaler",
            depends_on: &["dcw_mode"],
        },
        AceParameter {
            id: "custom_timesteps",
            kind: ParameterType::String,
            units: "CSV schedule",
            min: None,
            max: None,
            default: Value::String(String::new()),
            runner_auto: Some(Value::String(String::new())),
            ui: UiPlacement::Advanced,
            runner_field: "custom_timesteps",
            depends_on: &["inference_steps", "shift"],
        },
    ]
}

/// ACE-Step 1.5 BASE (`acestep-v15-base`), including every supported GGUF precision.
pub fn base_profile() -> AceProfile {
    AceProfile {
        family: FAMILY_BASE,
        turbo: false,
        engine_auto_steps: ENGINE_AUTO_STEPS_BASE,
        catalog_recommended_steps: CATALOG_RECOMMENDED_STEPS_BASE,
        engine_auto_shift: ENGINE_AUTO_SHIFT_BASE,
        engine_auto_guidance: ENGINE_AUTO_GUIDANCE,
        precisions: BASE_PRECISIONS,
        optional_lm_families: OPTIONAL_LM_FAMILIES,
        lm_required_for_text2music: true,
        parameters: base_parameters(),
    }
}

pub fn profile_for_family(family: &str) -> Option<AceProfile> {
    (family == FAMILY_BASE).then(base_profile)
}

pub fn profile_for_synthesis(synthesis: &str) -> Option<AceProfile> {
    synthesis
        .contains(FAMILY_BASE)
        .then(base_profile)
        .or_else(|| profile_for_family(synthesis))
}

fn merged_source(params: &Value) -> Value {
    let mut merged = params.clone();
    if let Some(target) = merged.as_object_mut() {
        // Older songs can carry these names as metadata, so only use job overrides.
        for field in NESTED_RENDER_FIELDS.iter().copied().chain(["skip_lm"]) {
            target.remove(field);
        }
        if let Some(object) = params.get("ace").and_then(Value::as_object) {
            for (key, value) in object {
                target.insert(key.clone(), value.clone());
            }
        }
    }
    merged
}

fn present<'a>(source: &'a Value, field: &str) -> Option<&'a Value> {
    source
        .get(field)
        .filter(|value| !value.is_null() && value.as_str() != Some(""))
}

/// Copy ACE generation fields from stored job params onto an ace-server JSON body.
pub fn overlay_runner_fields(params: &Value, request: &mut Value) {
    let source = merged_source(params);
    for field in TEXT_FIELDS
        .iter()
        .chain(VALUE_FIELDS)
        .chain(NESTED_RENDER_FIELDS)
    {
        if let Some(value) = present(&source, field) {
            request[*field] = value.clone();
        }
    }
    if present(&source, "guidance_scale").is_none() {
        if let Some(cfg) = present(&source, "cfg_scale") {
            request["guidance_scale"] = cfg.clone();
        }
    }
    let planning = !params["remix"].is_object()
        && source["skip_lm"] != true
        && source["audio_codes"]
            .as_str()
            .is_none_or(|codes| codes.trim().is_empty());
    let lm_cfg = source["lm_cfg_scale"]
        .as_f64()
        .unwrap_or(ENGINE_DEFAULT_LM_CFG);
    if planning && lm_cfg as f32 > 1.0 {
        if let Some(prompt) = source["lm_negative_prompt"]
            .as_str()
            .map(str::trim)
            .filter(|text| !text.is_empty())
        {
            request["lm_negative_prompt"] = json!(prompt);
        }
    }
}

/// Restore explicit lyrics and synthesis controls after the language model returns.
pub fn restore_synth_fields(forwarded: &Value, request: &mut Value) {
    for field in SYNTH_RESTORE_FIELDS {
        if let Some(value) = present(forwarded, field) {
            request[*field] = value.clone();
        }
    }
}

pub fn validate_runner_values(params: &Value) -> Result<()> {
    let source = merged_source(params);
    finite_range(&source, "guidance_scale", 0.0, 20.0)?;
    finite_range(&source, "shift", 0.0, 10.0)?;
    finite_range(&source, "lm_cfg_scale", 0.0, 20.0)?;
    finite_range(&source, "lm_top_p", 0.0, 1.0)?;
    finite_range(&source, "dcw_scaler", 0.0, 2.0)?;
    finite_range(&source, "dcw_high_scaler", 0.0, 2.0)?;
    finite_range(&source, "adapter_scale", 0.0, 4.0)?;
    integer_range(&source, "lm_top_k", 0, 1000)?;
    integer_range(&source, "stork_substeps", 1, 64)?;
    if let Some(solver) = source["solver"].as_str().filter(|value| !value.is_empty()) {
        if !SOLVERS.contains(&solver) {
            return Err(message("ace_invalid_solver"));
        }
    }
    if source.get("stork_substeps").is_some() && source["solver"].as_str() != Some("stork4") {
        return Err(message("ace_stork_substeps_requires_stork4"));
    }
    if let Some(mode) = source["dcw_mode"]
        .as_str()
        .filter(|value| !value.is_empty())
    {
        if !DCW_MODES.contains(&mode) {
            return Err(message("ace_invalid_dcw_mode"));
        }
    }
    if let Some(schedule) = source["custom_timesteps"]
        .as_str()
        .filter(|value| !value.is_empty())
    {
        schedule_steps(schedule)?;
    }
    if let Some(options) = params.get("ace").filter(|value| !value.is_null()) {
        AceOptions::deserialize(options).map_err(|_| message("ace_invalid_options"))?;
    }
    Ok(())
}

fn schedule_steps(schedule: &str) -> Result<usize> {
    let values = schedule
        .split(',')
        .map(|part| part.trim().parse::<f64>())
        .collect::<std::result::Result<Vec<_>, _>>()
        .map_err(|_| message("Custom timesteps must be comma-separated numbers"))?;
    let steps = values.len() - usize::from(values.last() == Some(&0.0));
    if values.len() < 2
        || steps > MAX_INFERENCE_STEPS as usize
        || values.iter().any(|value| !(0.0..=1.0).contains(value))
        || values.windows(2).any(|pair| pair[0] <= pair[1])
    {
        return Err(message(
            "Custom timesteps must decrease within 0–1 and use at most 200 steps",
        ));
    }
    Ok(steps)
}

pub(crate) fn validate_profile_values(synthesis: &str, params: &Value) -> Result<()> {
    validate_runner_values(params)?;
    let source = merged_source(params);
    render_options::validate(synthesis, &source)?;
    if synthesis.starts_with("acestep-v15-turbo-continuous-") && present(&source, "shift").is_some()
    {
        return Err(message(
            "TURBO-CONTINUOUS uses the checkpoint's internal shift",
        ));
    }
    Ok(())
}

/// Record the pinned server's defaults for omitted job options.
pub(crate) fn store_effective_options(synthesis: &str, params: &mut Value) {
    let mut options = params["ace"].as_object().cloned().unwrap_or_default();
    let remix = params["remix"].is_object();
    if !synthesis.starts_with("acestep-v15-turbo-continuous-")
        && options
            .get("custom_timesteps")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
    {
        let shift = options
            .get("shift")
            .and_then(Value::as_f64)
            .filter(|value| *value > 0.0)
            .unwrap_or(if synthesis.contains("turbo") {
                3.0
            } else {
                1.0
            });
        options.insert("shift".into(), json!(shift));
    }
    for (key, default) in [
        ("solver", json!("euler")),
        ("dcw_scaler", json!(0.0)),
        ("dcw_high_scaler", json!(0.0)),
        ("dcw_mode", json!("low")),
    ] {
        options.entry(key).or_insert(default);
    }
    let direct = options.get("skip_lm").and_then(Value::as_bool) == Some(true)
        || options
            .get("audio_codes")
            .and_then(Value::as_str)
            .is_some_and(|codes| !codes.trim().is_empty());
    if matches!(
        params["remix"]["mode"].as_str(),
        Some("cover" | "cover-nofsq")
    ) {
        options
            .entry("audio_cover_strength")
            .or_insert(json!(if params["remix"]["mode"] == "cover-nofsq" {
                0.4
            } else {
                0.2
            }));
    } else if !remix && !direct {
        if options.get("lm_seed").and_then(Value::as_i64) == Some(-1) {
            options.insert(
                "lm_seed".into(),
                json!(uuid::Uuid::new_v4().as_u128() as u32),
            );
        }
        for (key, default) in [
            ("lm_cfg_scale", json!(2.0)),
            ("lm_top_p", json!(0.9)),
            ("lm_top_k", json!(0)),
        ] {
            options.entry(key).or_insert(default);
        }
    }
    if let Some(steps) = options
        .get("custom_timesteps")
        .and_then(Value::as_str)
        .and_then(|schedule| schedule_steps(schedule).ok())
    {
        params["inference_steps"] = json!(steps);
    }
    if params["cfg_scale"].as_f64().is_some_and(|cfg| cfg == 0.0) {
        params["cfg_scale"] = json!(1.0);
    }
    params["ace"] = Value::Object(options);
}

fn finite_range(source: &Value, field: &str, min: f64, max: f64) -> Result<()> {
    let Some(value) = source.get(field).and_then(Value::as_f64) else {
        return Ok(());
    };
    if !value.is_finite() || !(min..=max).contains(&value) {
        return Err(message(format!("ace_invalid_{field}")));
    }
    Ok(())
}

fn integer_range(source: &Value, field: &str, min: i64, max: i64) -> Result<()> {
    let Some(value) = source.get(field).and_then(Value::as_i64) else {
        return Ok(());
    };
    if !(min..=max).contains(&value) {
        return Err(message(format!("ace_invalid_{field}")));
    }
    Ok(())
}

/// Resolve the values the pinned runner will use for BASE when a field is omitted.
pub fn effective_base_values(params: &Value, synthesis: &str) -> Value {
    let source = merged_source(params);
    let steps = generation_limits::effective_steps(source["inference_steps"].as_u64(), synthesis);
    let guidance = source["guidance_scale"]
        .as_f64()
        .filter(|value| *value > 0.0)
        .unwrap_or(ENGINE_AUTO_GUIDANCE);
    let shift = source["shift"]
        .as_f64()
        .filter(|value| *value > 0.0)
        .unwrap_or(ENGINE_AUTO_SHIFT_BASE);
    json!({
        "inference_steps": steps,
        "guidance_scale": guidance,
        "shift": shift,
        "lm_temperature": source["lm_temperature"].as_f64().unwrap_or(ENGINE_DEFAULT_LM_TEMPERATURE),
        "lm_cfg_scale": source["lm_cfg_scale"].as_f64().unwrap_or(ENGINE_DEFAULT_LM_CFG),
        "use_cot_caption": source["use_cot_caption"].as_bool().unwrap_or(APP_DEFAULT_USE_COT),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negative_prompt_only_reaches_active_language_planning() {
        let negative = json!("overdriven guitars");
        for (overrides, remix, expected) in [
            (json!({"lm_cfg_scale": 2}), Value::Null, negative.clone()),
            (json!({"lm_cfg_scale": 1}), Value::Null, Value::Null),
            (json!({"skip_lm": true}), Value::Null, Value::Null),
            (json!({"audio_codes": "1,2"}), Value::Null, Value::Null),
            (json!({}), json!({"mode": "cover"}), Value::Null),
        ] {
            let mut params = json!({"ace": overrides, "remix": remix});
            params["ace"]["lm_negative_prompt"] = negative.clone();
            let mut request = json!({});
            overlay_runner_fields(&params, &mut request);
            assert_eq!(request["lm_negative_prompt"], expected, "{params}");
        }
    }

    #[test]
    fn base_descriptor_pins_engine_autos_and_catalog_defaults() {
        let profile = base_profile();
        assert_eq!(profile.family, FAMILY_BASE);
        assert!(!profile.turbo);
        assert_eq!(profile.engine_auto_steps, 50);
        assert_eq!(profile.catalog_recommended_steps, 80);
        assert_eq!(profile.engine_auto_shift, 1.0);
        assert_eq!(profile.engine_auto_guidance, 1.0);
        assert_eq!(profile.precisions, BASE_PRECISIONS);
        assert!(profile.lm_required_for_text2music);
        assert_eq!(
            generation_limits::effective_steps(None, "acestep-v15-base-Q8_0.gguf"),
            50
        );
        assert_eq!(
            generation_limits::effective_steps(Some(120), "acestep-v15-base-BF16.gguf"),
            120
        );
        assert_eq!(
            PINNED_SOURCE,
            "https://github.com/ServeurpersoCom/acestep.cpp"
        );
        assert_eq!(PINNED_ENGINE_LABEL, "b7ba6d9-sandbox2-steps200");
        assert_eq!(
            profile_for_synthesis("acestep-v15-base-Q4_K_M.gguf")
                .unwrap()
                .family,
            FAMILY_BASE
        );
        assert!(profile_for_synthesis("acestep-v15-sft-Q8_0.gguf").is_none());
    }

    #[test]
    fn omitted_base_shift_resolves_to_the_engine_auto_not_the_turbo_shift() {
        let effective = effective_base_values(&json!({}), "acestep-v15-base-Q8_0.gguf");
        assert_eq!(effective["inference_steps"], 50);
        assert_eq!(effective["shift"], 1.0);
        assert_eq!(effective["guidance_scale"], 1.0);
        assert_eq!(effective["use_cot_caption"], false);
    }

    #[test]
    fn nested_ace_shift_is_forwarded_and_restored_onto_the_synth_payload() {
        let params = json!({
            "inference_steps": 120,
            "ace": { "shift": 2.5, "guidance_scale": 1.8, "lm_cfg_scale": 3.0 }
        });
        validate_runner_values(&params).unwrap();
        let mut request = json!({"output_format":"wav16"});
        overlay_runner_fields(&params, &mut request);
        assert_eq!(request["shift"], 2.5);
        assert_eq!(request["guidance_scale"], 1.8);
        assert_eq!(request["lm_cfg_scale"], 3.0);
        assert_eq!(request["inference_steps"], 120);
        let mut synth = json!({"caption":"from-lm","audio_codes":"1,2,3"});
        restore_synth_fields(&request, &mut synth);
        assert_eq!(synth["shift"], 2.5);
        assert_eq!(synth["guidance_scale"], 1.8);
        assert_eq!(synth["caption"], "from-lm");
        let mut from_shared = json!({});
        overlay_runner_fields(&json!({"cfg_scale": 1.8}), &mut from_shared);
        assert_eq!(from_shared["guidance_scale"], 1.8);
    }

    #[test]
    fn invalid_base_controls_are_rejected_without_clamping() {
        assert!(validate_runner_values(&json!({"shift": 11.0})).is_err());
        assert!(validate_runner_values(&json!({"guidance_scale": -0.1})).is_err());
        assert!(validate_runner_values(&json!({"solver": "rk4"})).is_err());
        assert!(validate_runner_values(&json!({"solver": "euler", "stork_substeps": 8})).is_err());
        assert!(validate_runner_values(&json!({"custom_timesteps": "1"})).is_err());
        assert!(validate_runner_values(&json!({"ace": {"shift": 2.5, "unknown": 1}})).is_err());
        validate_runner_values(&json!({"solver": "stork4", "stork_substeps": 8})).unwrap();
    }
}
