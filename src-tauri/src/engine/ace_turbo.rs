//! ACE-Step 1.5 TURBO (`acestep-v15-turbo`) settings, defaults and validation.
//!
//! Shift and Continuous GGUF families are separate variants. Shared ace-server
//! transport stays in the ACE family module owned by GitHub #268.

use crate::{
    engine::ace::{AceParameter, AceProfile, ParameterType, UiPlacement},
    error::{message, Result},
    generation_limits::MAX_INFERENCE_STEPS,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Catalog family for every Standard TURBO precision.
pub const FAMILY: &str = "acestep-v15-turbo";
/// Precisions published for this family. Generation parameters do not vary by precision.
pub const PRECISIONS: &[&str] = &["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"];
/// Pinned acestep.cpp revision used by the macOS and Linux desktop engines.
pub const SOURCE_REVISION: &str = "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253";
/// Desktop engine label on macOS (`VERSION.desktop.json`).
pub const DESKTOP_REVISION: &str = "b7ba6d9-sandbox2-steps200";
/// Catalog weight revision for every Standard TURBO GGUF.
pub const CATALOG_REVISION: &str = "666ac70204440867d8c01ba4b119cc79c95b370a";

pub const DEFAULT_INFERENCE_STEPS: u32 = 8;
pub const DEFAULT_GUIDANCE_SCALE: f64 = 1.0;
pub const DEFAULT_SHIFT: f64 = 3.0;
pub const DEFAULT_LM_CFG_SCALE: f64 = 2.0;
pub const DEFAULT_LM_TEMPERATURE: f64 = 0.85;
pub const DEFAULT_LM_TOP_P: f64 = 0.9;
pub const DEFAULT_LM_TOP_K: i32 = 0;
pub const DEFAULT_STORK_SUBSTEPS: u32 = 10;
pub const DEFAULT_SOLVER: &str = "euler";
pub const DEFAULT_LM_MODE: &str = "generate";
pub const DEFAULT_DCW_MODE: &str = "low";

const SOLVERS: &[&str] = &["euler", "sde", "dpm3m", "stork4"];
const LM_MODES: &[&str] = &["generate", "inspire", "format"];
const DCW_MODES: &[&str] = &["low", "high", "double", "pix"];

/// TURBO-specific controls that are not already first-class `GenerateRequest` fields.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AceTurboOptions {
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
    pub lm_negative_prompt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lm_mode: Option<String>,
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
    pub use_cot_caption: Option<bool>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AceTurboEffective {
    pub inference_steps: u32,
    pub guidance_scale: f64,
    pub shift: f64,
    pub lm_cfg_scale: f64,
    pub lm_top_p: f64,
    pub lm_top_k: i32,
    pub lm_negative_prompt: String,
    pub lm_mode: String,
    pub solver: String,
    pub stork_substeps: u32,
    pub dcw_scaler: f64,
    pub dcw_high_scaler: f64,
    pub dcw_mode: String,
    pub custom_timesteps: String,
    pub use_cot_caption: bool,
}

impl AceTurboEffective {
    pub fn defaults() -> Self {
        Self {
            inference_steps: DEFAULT_INFERENCE_STEPS,
            guidance_scale: DEFAULT_GUIDANCE_SCALE,
            shift: DEFAULT_SHIFT,
            lm_cfg_scale: DEFAULT_LM_CFG_SCALE,
            lm_top_p: DEFAULT_LM_TOP_P,
            lm_top_k: DEFAULT_LM_TOP_K,
            lm_negative_prompt: String::new(),
            lm_mode: DEFAULT_LM_MODE.into(),
            solver: DEFAULT_SOLVER.into(),
            stork_substeps: DEFAULT_STORK_SUBSTEPS,
            dcw_scaler: 0.0,
            dcw_high_scaler: 0.0,
            dcw_mode: DEFAULT_DCW_MODE.into(),
            custom_timesteps: String::new(),
            use_cot_caption: false,
        }
    }
}

/// True for Standard TURBO GGUF files, excluding Shift, Continuous and XL families.
pub fn matches_synthesis(file: &str) -> bool {
    let name = file
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(file)
        .trim_end_matches(".gguf");
    PRECISIONS
        .iter()
        .any(|precision| name.eq_ignore_ascii_case(&format!("{FAMILY}-{precision}")))
}

pub fn lm_stage_applies(params: &Value) -> bool {
    params.get("remix").is_none()
        && params["model_selection"]["language"]
            .as_str()
            .is_some_and(|language| !language.is_empty())
}

impl AceTurboOptions {
    pub fn from_params(params: &Value) -> Result<Self> {
        let nested: Self = match params.get("ace_turbo").filter(|value| !value.is_null()) {
            Some(value) => serde_json::from_value(value.clone())?,
            None => Self::default(),
        };
        let ace = params.get("ace").cloned().unwrap_or(Value::Null);
        Ok(Self {
            guidance_scale: nested
                .guidance_scale
                .or_else(|| finite_f64(params.get("guidance_scale")))
                .or_else(|| finite_f64(ace.get("guidance_scale")))
                .or_else(|| finite_f64(params.get("cfg_scale"))),
            shift: nested
                .shift
                .or_else(|| finite_f64(params.get("shift")))
                .or_else(|| finite_f64(ace.get("shift"))),
            lm_cfg_scale: nested
                .lm_cfg_scale
                .or_else(|| finite_f64(params.get("lm_cfg_scale")))
                .or_else(|| finite_f64(ace.get("lm_cfg_scale"))),
            lm_top_p: nested
                .lm_top_p
                .or_else(|| finite_f64(params.get("lm_top_p")))
                .or_else(|| finite_f64(ace.get("lm_top_p"))),
            lm_top_k: nested.lm_top_k.or_else(|| {
                params["lm_top_k"]
                    .as_i64()
                    .or_else(|| ace["lm_top_k"].as_i64())
                    .map(|value| value as i32)
            }),
            lm_negative_prompt: nested
                .lm_negative_prompt
                .or_else(|| nonempty_string(params.get("lm_negative_prompt"))),
            lm_mode: nested
                .lm_mode
                .or_else(|| nonempty_string(params.get("lm_mode"))),
            solver: nested
                .solver
                .or_else(|| nonempty_string(params.get("solver")))
                .or_else(|| nonempty_string(ace.get("solver"))),
            stork_substeps: nested.stork_substeps.or_else(|| {
                params["stork_substeps"]
                    .as_u64()
                    .or_else(|| ace["stork_substeps"].as_u64())
                    .map(|value| value as u32)
            }),
            dcw_scaler: nested
                .dcw_scaler
                .or_else(|| finite_f64(params.get("dcw_scaler")))
                .or_else(|| finite_f64(ace.get("dcw_scaler"))),
            dcw_high_scaler: nested
                .dcw_high_scaler
                .or_else(|| finite_f64(params.get("dcw_high_scaler")))
                .or_else(|| finite_f64(ace.get("dcw_high_scaler"))),
            dcw_mode: nested
                .dcw_mode
                .or_else(|| nonempty_string(params.get("dcw_mode")))
                .or_else(|| nonempty_string(ace.get("dcw_mode"))),
            custom_timesteps: nested
                .custom_timesteps
                .or_else(|| nonempty_string(params.get("custom_timesteps")))
                .or_else(|| nonempty_string(ace.get("custom_timesteps"))),
            use_cot_caption: nested.use_cot_caption.or_else(|| {
                params
                    .get("use_cot_caption")
                    .and_then(Value::as_bool)
                    .or_else(|| ace.get("use_cot_caption").and_then(Value::as_bool))
            }),
        })
    }

    pub fn validate(&self, has_lm: bool) -> Result<()> {
        if self
            .guidance_scale
            .is_some_and(|value| !value.is_finite() || !(0.0..=20.0).contains(&value))
            || self
                .shift
                .is_some_and(|value| !value.is_finite() || !(0.0..=10.0).contains(&value))
            || self
                .lm_cfg_scale
                .is_some_and(|value| !value.is_finite() || value < 0.0)
            || self
                .lm_top_p
                .is_some_and(|value| !value.is_finite() || !(value > 0.0 && value <= 1.0))
            || self.lm_top_k.is_some_and(|value| value < 0)
            || self
                .dcw_scaler
                .is_some_and(|value| !value.is_finite() || value < 0.0)
            || self
                .dcw_high_scaler
                .is_some_and(|value| !value.is_finite() || value < 0.0)
            || self.stork_substeps == Some(0)
        {
            return Err(message("ace_turbo_invalid_options"));
        }
        if let Some(prompt) = &self.lm_negative_prompt {
            if prompt.len() > 8 * 1024 || prompt.contains('\0') {
                return Err(message("ace_turbo_invalid_negative_prompt"));
            }
        }
        if let Some(mode) = &self.lm_mode {
            if !LM_MODES.contains(&mode.as_str()) {
                return Err(message("ace_turbo_invalid_lm_mode"));
            }
            if mode != DEFAULT_LM_MODE {
                return Err(message("ace_turbo_lm_mode_requires_generate"));
            }
        }
        if self
            .solver
            .as_deref()
            .is_some_and(|solver| !SOLVERS.contains(&solver))
        {
            return Err(message("ace_turbo_invalid_solver"));
        }
        if self.stork_substeps.is_some()
            && self.solver.as_deref().unwrap_or(DEFAULT_SOLVER) != "stork4"
        {
            return Err(message("ace_turbo_stork_requires_stork4"));
        }
        if self
            .dcw_mode
            .as_deref()
            .is_some_and(|mode| !DCW_MODES.contains(&mode))
        {
            return Err(message("ace_turbo_invalid_dcw_mode"));
        }
        if self.dcw_high_scaler.is_some()
            && self.dcw_mode.as_deref().unwrap_or(DEFAULT_DCW_MODE) != "double"
        {
            return Err(message("ace_turbo_high_scaler_requires_double"));
        }
        if let Some(schedule) = &self.custom_timesteps {
            if parse_timesteps(schedule).is_none() {
                return Err(message("ace_turbo_invalid_custom_timesteps"));
            }
        }
        if !has_lm
            && (self.lm_cfg_scale.is_some()
                || self.lm_top_p.is_some()
                || self.lm_top_k.is_some()
                || self
                    .lm_negative_prompt
                    .as_deref()
                    .is_some_and(|prompt| !prompt.is_empty())
                || self.lm_mode.is_some())
        {
            return Err(message("ace_turbo_lm_controls_require_language_model"));
        }
        Ok(())
    }

    pub fn effective(&self, inference_steps: u32, use_cot_caption: bool) -> AceTurboEffective {
        let mut values = AceTurboEffective::defaults();
        values.inference_steps = if inference_steps == 0 {
            DEFAULT_INFERENCE_STEPS
        } else {
            inference_steps.min(MAX_INFERENCE_STEPS)
        };
        values.guidance_scale = self
            .guidance_scale
            .filter(|value| *value > 0.0)
            .unwrap_or(DEFAULT_GUIDANCE_SCALE);
        values.shift = self
            .shift
            .filter(|value| *value > 0.0)
            .unwrap_or(DEFAULT_SHIFT);
        values.lm_cfg_scale = self.lm_cfg_scale.unwrap_or(DEFAULT_LM_CFG_SCALE);
        values.lm_top_p = self.lm_top_p.unwrap_or(DEFAULT_LM_TOP_P);
        values.lm_top_k = self.lm_top_k.unwrap_or(DEFAULT_LM_TOP_K);
        values.lm_negative_prompt = self.lm_negative_prompt.clone().unwrap_or_default();
        values.lm_mode = self
            .lm_mode
            .clone()
            .unwrap_or_else(|| DEFAULT_LM_MODE.into());
        values.solver = self.solver.clone().unwrap_or_else(|| DEFAULT_SOLVER.into());
        values.stork_substeps = self.stork_substeps.unwrap_or(DEFAULT_STORK_SUBSTEPS);
        values.dcw_scaler = self.dcw_scaler.unwrap_or(0.0);
        values.dcw_high_scaler = self.dcw_high_scaler.unwrap_or(0.0);
        values.dcw_mode = self
            .dcw_mode
            .clone()
            .unwrap_or_else(|| DEFAULT_DCW_MODE.into());
        values.custom_timesteps = self.custom_timesteps.clone().unwrap_or_default();
        values.use_cot_caption = self.use_cot_caption.unwrap_or(use_cot_caption);
        values
    }
}

/// Resolve TURBO defaults onto a stored job without rewriting omitted historical fields
/// unless this is a new request that should record the effective runner values.
pub fn persist_effective(params: &mut Value) -> Result<()> {
    if !matches_synthesis(
        params["model_selection"]["synthesis"]
            .as_str()
            .or_else(|| params["synth_model"].as_str())
            .unwrap_or_default(),
    ) {
        return Ok(());
    }
    let options = AceTurboOptions::from_params(params)?;
    let has_lm = lm_stage_applies(params);
    options.validate(has_lm)?;
    let steps = params["inference_steps"].as_u64().unwrap_or(0) as u32;
    let use_cot = params["use_cot_caption"].as_bool().unwrap_or(false);
    let effective = options.effective(steps, use_cot);
    params["inference_steps"] = json!(effective.inference_steps);
    params["guidance_scale"] = json!(effective.guidance_scale);
    params["shift"] = json!(effective.shift);
    let mut stored = options.clone();
    stored.guidance_scale = Some(effective.guidance_scale);
    stored.shift = Some(effective.shift);
    stored.solver = Some(effective.solver.clone());
    stored.use_cot_caption = Some(effective.use_cot_caption);
    if has_lm {
        stored.lm_cfg_scale = Some(effective.lm_cfg_scale);
        stored.lm_top_p = Some(effective.lm_top_p);
        stored.lm_top_k = Some(effective.lm_top_k);
        stored.lm_mode = Some(effective.lm_mode.clone());
        params["lm_cfg_scale"] = json!(effective.lm_cfg_scale);
        params["lm_top_p"] = json!(effective.lm_top_p);
        params["lm_top_k"] = json!(effective.lm_top_k);
        params["lm_mode"] = json!(effective.lm_mode);
        if !effective.lm_negative_prompt.is_empty() {
            params["lm_negative_prompt"] = json!(effective.lm_negative_prompt);
        }
    }
    params["ace_turbo"] = serde_json::to_value(&stored)?;
    merge_shared_ace(params, &effective, has_lm);
    params["solver"] = json!(effective.solver);
    if effective.solver == "stork4" {
        params["stork_substeps"] = json!(effective.stork_substeps);
    }
    if effective.dcw_scaler > 0.0 || effective.dcw_high_scaler > 0.0 {
        params["dcw_scaler"] = json!(effective.dcw_scaler);
        params["dcw_mode"] = json!(effective.dcw_mode);
        if effective.dcw_mode == "double" {
            params["dcw_high_scaler"] = json!(effective.dcw_high_scaler);
        }
    }
    if !effective.custom_timesteps.is_empty() {
        params["custom_timesteps"] = json!(effective.custom_timesteps);
    }
    Ok(())
}

/// Overlay TURBO fields onto an outgoing ace-server JSON body.
pub fn apply_runner_fields(request: &mut Value, params: &Value) -> Result<()> {
    let options = AceTurboOptions::from_params(params)?;
    let has_lm = lm_stage_applies(params) || lm_stage_applies(request);
    options.validate(has_lm)?;
    let steps = params["inference_steps"]
        .as_u64()
        .or_else(|| request["inference_steps"].as_u64())
        .unwrap_or(0) as u32;
    let use_cot = params["use_cot_caption"]
        .as_bool()
        .or_else(|| request["use_cot_caption"].as_bool())
        .unwrap_or(false);
    let effective = options.effective(steps, use_cot);
    request["inference_steps"] = json!(effective.inference_steps);
    request["guidance_scale"] = json!(effective.guidance_scale);
    request["shift"] = json!(effective.shift);
    request["solver"] = json!(effective.solver);
    if effective.solver == "stork4" {
        request["stork_substeps"] = json!(effective.stork_substeps);
    }
    if has_lm {
        request["lm_cfg_scale"] = json!(effective.lm_cfg_scale);
        request["lm_top_p"] = json!(effective.lm_top_p);
        request["lm_top_k"] = json!(effective.lm_top_k);
        request["lm_mode"] = json!(effective.lm_mode);
        request["use_cot_caption"] = json!(effective.use_cot_caption);
        if !effective.lm_negative_prompt.is_empty() {
            request["lm_negative_prompt"] = json!(effective.lm_negative_prompt);
        }
    }
    if effective.dcw_scaler > 0.0 || effective.dcw_high_scaler > 0.0 {
        request["dcw_scaler"] = json!(effective.dcw_scaler);
        request["dcw_mode"] = json!(effective.dcw_mode);
        if effective.dcw_mode == "double" {
            request["dcw_high_scaler"] = json!(effective.dcw_high_scaler);
        }
    }
    if !effective.custom_timesteps.is_empty() {
        request["custom_timesteps"] = json!(effective.custom_timesteps);
    }
    Ok(())
}

fn finite_f64(value: Option<&Value>) -> Option<f64> {
    value
        .and_then(Value::as_f64)
        .filter(|number| number.is_finite())
}

fn nonempty_string(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

fn merge_shared_ace(params: &mut Value, effective: &AceTurboEffective, has_lm: bool) {
    let Some(root) = params.as_object_mut() else {
        return;
    };
    let mut ace = root.get("ace").cloned().unwrap_or_else(|| json!({}));
    let Some(fields) = ace.as_object_mut() else {
        return;
    };
    fields.insert("guidance_scale".into(), json!(effective.guidance_scale));
    fields.insert("shift".into(), json!(effective.shift));
    fields.insert("solver".into(), json!(effective.solver));
    if has_lm {
        fields.insert("lm_cfg_scale".into(), json!(effective.lm_cfg_scale));
        fields.insert("lm_top_p".into(), json!(effective.lm_top_p));
        fields.insert("lm_top_k".into(), json!(effective.lm_top_k));
    }
    if effective.solver == "stork4" {
        fields.insert("stork_substeps".into(), json!(effective.stork_substeps));
    }
    if !effective.custom_timesteps.is_empty() {
        fields.insert("custom_timesteps".into(), json!(effective.custom_timesteps));
    }
    root.insert("ace".into(), ace);
}

/// JSON the pinned ace-server should receive for Standard TURBO text-to-music.
pub fn runner_payload(params: &Value, lm_model: &str, synth_model: &str) -> Result<Value> {
    if !matches_synthesis(synth_model) {
        return Err(message("ace_turbo_unknown_weights"));
    }
    let options = AceTurboOptions::from_params(params)?;
    let has_lm = lm_stage_applies(params) || !lm_model.is_empty();
    options.validate(has_lm)?;
    let mut request = json!({
        "lm_model": lm_model,
        "synth_model": synth_model,
        "output_format": "wav16",
        "peak_clip": 0,
        "task_type": "text2music",
    });
    for field in [
        "caption",
        "lyrics",
        "bpm",
        "duration",
        "keyscale",
        "timesignature",
        "vocal_language",
        "seed",
        "lm_temperature",
        "use_cot_caption",
    ] {
        if let Some(value) = params
            .get(field)
            .filter(|value| !value.is_null() && value.as_str() != Some(""))
        {
            request[field] = value.clone();
        }
    }
    apply_runner_fields(&mut request, params)?;
    if let Some(seed) = request["seed"].as_u64() {
        request["lm_seed"] = json!(seed as u32);
    }
    Ok(request)
}

/// Family descriptor for #268 to register next to BASE.
pub fn turbo_profile() -> AceProfile {
    AceProfile {
        family: FAMILY,
        turbo: true,
        engine_auto_steps: DEFAULT_INFERENCE_STEPS,
        catalog_recommended_steps: DEFAULT_INFERENCE_STEPS,
        engine_auto_shift: DEFAULT_SHIFT,
        engine_auto_guidance: DEFAULT_GUIDANCE_SCALE,
        precisions: PRECISIONS,
        optional_lm_families: &[
            "acestep-5Hz-lm-0.6B",
            "acestep-5Hz-lm-1.7B",
            "acestep-5Hz-lm-4B",
        ],
        lm_required_for_text2music: true,
        parameters: turbo_parameters(),
    }
}

fn turbo_parameters() -> Vec<AceParameter> {
    vec![
        AceParameter {
            id: "inference_steps",
            kind: ParameterType::Integer,
            units: "DiT steps",
            min: Some(1.0),
            max: Some(MAX_INFERENCE_STEPS as f64),
            default: Value::from(DEFAULT_INFERENCE_STEPS),
            runner_auto: Some(Value::from(DEFAULT_INFERENCE_STEPS)),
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
            default: Value::from(DEFAULT_GUIDANCE_SCALE),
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
            default: Value::from(DEFAULT_SHIFT),
            runner_auto: Some(Value::from(0.0)),
            ui: UiPlacement::Advanced,
            runner_field: "shift",
            depends_on: &["custom_timesteps"],
        },
    ]
}

fn parse_timesteps(schedule: &str) -> Option<Vec<f64>> {
    let values: Option<Vec<f64>> = schedule
        .split(',')
        .map(|part| {
            part.trim()
                .parse()
                .ok()
                .filter(|value: &f64| value.is_finite())
        })
        .collect();
    values.filter(|steps| steps.len() >= 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_standard_turbo_precisions_match() {
        for precision in PRECISIONS {
            assert!(matches_synthesis(&format!(
                "acestep-v15-turbo-{precision}.gguf"
            )));
            assert!(matches_synthesis(&format!(
                "/models/acestep-v15-turbo-{precision}.gguf"
            )));
        }
        for other in [
            "acestep-v15-turbo-continuous-Q8_0.gguf",
            "acestep-v15-turbo-shift1-Q8_0.gguf",
            "acestep-v15-turbo-shift3-Q6_K.gguf",
            "acestep-v15-xl-turbo-Q8_0.gguf",
            "acestep-v15-sft-Q8_0.gguf",
            "acestep-v15-sftturbo50-Q8_0.gguf",
        ] {
            assert!(!matches_synthesis(other), "{other}");
        }
    }

    #[test]
    fn omitted_fields_resolve_to_pinned_turbo_defaults() {
        let effective = AceTurboOptions::default().effective(0, false);
        assert_eq!(effective.inference_steps, 8);
        assert_eq!(effective.guidance_scale, 1.0);
        assert_eq!(effective.shift, 3.0);
        assert_eq!(effective.lm_cfg_scale, 2.0);
        assert_eq!(effective.lm_mode, "generate");
        assert!(!effective.use_cot_caption);
    }

    #[test]
    fn non_default_shift_reaches_the_runner_overlay() {
        let params = json!({
            "model_selection": {
                "provider": "ace-step",
                "synthesis": "acestep-v15-turbo-Q8_0.gguf",
                "language": "acestep-5Hz-lm-0.6B-Q8_0.gguf"
            },
            "inference_steps": 12,
            "ace_turbo": { "shift": 2.5, "guidance_scale": 0.5, "lm_cfg_scale": 1.5 }
        });
        let mut request = json!({
            "synth_model": "acestep-v15-turbo-Q8_0.gguf",
            "inference_steps": 12,
            "model_selection": params["model_selection"]
        });
        apply_runner_fields(&mut request, &params).unwrap();
        assert_eq!(request["inference_steps"], 12);
        assert_eq!(request["guidance_scale"], 0.5);
        assert_eq!(request["shift"], 2.5);
        assert_eq!(request["lm_cfg_scale"], 1.5);
        assert_eq!(request["lm_mode"], "generate");
        assert_eq!(request["solver"], "euler");
    }

    #[test]
    fn old_jobs_without_turbo_fields_keep_auto_defaults() {
        let mut params = json!({
            "model_selection": {
                "provider": "ace-step",
                "synthesis": "acestep-v15-turbo-Q4_K_M.gguf",
                "language": "acestep-5Hz-lm-4B-Q8_0.gguf"
            },
            "inference_steps": 8,
            "use_cot_caption": false
        });
        persist_effective(&mut params).unwrap();
        assert_eq!(params["guidance_scale"], 1.0);
        assert_eq!(params["shift"], 3.0);
        assert_eq!(params["ace_turbo"]["guidance_scale"], 1.0);
        assert_eq!(params["ace_turbo"]["shift"], 3.0);
        assert_eq!(params["ace_turbo"]["lm_cfg_scale"], 2.0);
    }

    #[test]
    fn nested_shared_ace_shift_is_the_family_contract() {
        let options = AceTurboOptions::from_params(
            &json!({ "ace": { "shift": 2.5, "guidance_scale": 1.4 } }),
        )
        .unwrap();
        assert_eq!(options.shift, Some(2.5));
        assert_eq!(options.guidance_scale, Some(1.4));
        let from_cfg =
            AceTurboOptions::from_params(&json!({ "cfg_scale": 1.4, "ace_turbo": {} })).unwrap();
        assert_eq!(from_cfg.guidance_scale, Some(1.4));
        let profile = turbo_profile();
        assert!(profile.turbo);
        assert_eq!(profile.family, FAMILY);
        assert_eq!(profile.engine_auto_steps, 8);
        assert_eq!(profile.engine_auto_shift, 3.0);
        assert_eq!(CATALOG_REVISION, "666ac70204440867d8c01ba4b119cc79c95b370a");
    }

    #[test]
    fn remix_rejects_language_model_controls() {
        let options = AceTurboOptions {
            lm_cfg_scale: Some(3.0),
            ..Default::default()
        };
        assert!(options.validate(false).is_err());
        assert!(options.validate(true).is_ok());
    }

    #[test]
    fn inspire_mode_is_rejected_because_the_editor_needs_audio_codes() {
        let options = AceTurboOptions {
            lm_mode: Some("inspire".into()),
            ..Default::default()
        };
        assert!(options.validate(true).is_err());
    }

    #[test]
    fn custom_timesteps_need_at_least_two_finite_values() {
        let ok = AceTurboOptions {
            custom_timesteps: Some("0.97,0.5,0".into()),
            ..Default::default()
        };
        assert!(ok.validate(false).is_ok());
        let bad = AceTurboOptions {
            custom_timesteps: Some("0.5".into()),
            ..Default::default()
        };
        assert!(bad.validate(false).is_err());
    }
}
