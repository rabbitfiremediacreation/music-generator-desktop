//! ACE-Step 1.5 SFT (`acestep-v15-sft`) for GitHub #269.
//!
//! Common ACE forwarding lives in [`super::ace`] (#268). This module owns the
//! SFT descriptor, GPU catalog default of 80 steps (engine auto is 50) and
//! optional LM CoT planning. Precisions share one request shape.

use super::ace::{
    overlay_runner_fields, restore_synth_fields, validate_runner_values, AceParameter, AceProfile,
    ParameterType, UiPlacement, APP_DEFAULT_USE_COT, ENGINE_AUTO_GUIDANCE, ENGINE_DEFAULT_LM_CFG,
    ENGINE_DEFAULT_LM_TEMPERATURE, ENGINE_DEFAULT_LM_TOP_P, ENGINE_DEFAULT_USE_COT,
};
use crate::{error::Result, generation_limits::MAX_INFERENCE_STEPS};
use serde_json::{json, Value};

pub const FAMILY: &str = "acestep-v15-sft";
pub const PROVIDER: &str = "ace-step";
pub const PINNED_SOURCE: &str = "https://github.com/ServeurpersoCom/acestep.cpp";
pub const PINNED_REVISION: &str = "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253";
pub const PINNED_ENGINE_LABEL: &str = "b7ba6d9-sandbox2-steps200";
pub const CATALOG_REVISION: &str = "666ac70204440867d8c01ba4b119cc79c95b370a";

pub const PRECISIONS: &[&str] = &["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"];
pub const FILES: &[&str] = &[
    "acestep-v15-sft-BF16.gguf",
    "acestep-v15-sft-Q4_K_M.gguf",
    "acestep-v15-sft-Q5_K_M.gguf",
    "acestep-v15-sft-Q6_K.gguf",
    "acestep-v15-sft-Q8_0.gguf",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SftWeight {
    pub precision: &'static str,
    pub file: &'static str,
    pub sha256: &'static str,
    pub estimated_bytes: u64,
}

/// Pinned GGUF inventory. Precisions share one DiT / LM request shape.
pub const WEIGHTS: &[SftWeight] = &[
    SftWeight {
        precision: "BF16",
        file: "acestep-v15-sft-BF16.gguf",
        sha256: "82db4849bfa9fd6438f049a5bce3fbd57b70f57e7433238db2d97becd0eee282",
        estimated_bytes: 4_791_642_016,
    },
    SftWeight {
        precision: "Q4_K_M",
        file: "acestep-v15-sft-Q4_K_M.gguf",
        sha256: "2531bb61b9e5017fbc8875446e02f54b052eeec41ba3200dd72c6061b59b33d0",
        estimated_bytes: 1_445_710_208,
    },
    SftWeight {
        precision: "Q5_K_M",
        file: "acestep-v15-sft-Q5_K_M.gguf",
        sha256: "ad8fd75d58c53b3e6a6b23c2660df8f65d96603118a2a5e3c67a744c470efb82",
        estimated_bytes: 1_700_140_160,
    },
    SftWeight {
        precision: "Q6_K",
        file: "acestep-v15-sft-Q6_K.gguf",
        sha256: "8ebf354d21058283fc65f377ceb3488901159cfc96866dd23f2c49347535061b",
        estimated_bytes: 1_970_472_000,
    },
    SftWeight {
        precision: "Q8_0",
        file: "acestep-v15-sft-Q8_0.gguf",
        sha256: "17f1984e48aaab27b3eb8ccbf0b754a6656e677884c60ea7003845cfc0059b70",
        estimated_bytes: 2_549_527_936,
    },
];
const OPTIONAL_LM_FAMILIES: &[&str] = &[
    "acestep-5Hz-lm-0.6B",
    "acestep-5Hz-lm-1.7B",
    "acestep-5Hz-lm-4B",
];

/// Catalog / GPU editor default. Distinct from ace-server auto (50).
pub const CATALOG_RECOMMENDED_STEPS: u32 = 80;
/// Pinned ace-server auto when `inference_steps` is 0 on a non-turbo DiT.
pub const ENGINE_AUTO_STEPS: u32 = 50;
pub const CPU_RECOMMENDED_STEPS: u32 = 30;
/// Official SFT CFG. Same numeric value as ace-server auto, stored explicitly.
pub const MODEL_DEFAULT_GUIDANCE: f64 = 1.0;
/// Official SFT flow shift. Same numeric value as non-turbo ace-server auto.
pub const MODEL_DEFAULT_SHIFT: f64 = 1.0;
pub const ENGINE_AUTO_SHIFT: f64 = 1.0;
pub const INVENTED_LYRICS_TEMPERATURE_CAP: f64 = 0.85;

fn parameters() -> Vec<AceParameter> {
    vec![
        AceParameter {
            id: "inference_steps",
            kind: ParameterType::Integer,
            units: "DiT steps",
            min: Some(1.0),
            max: Some(MAX_INFERENCE_STEPS as f64),
            default: Value::from(CATALOG_RECOMMENDED_STEPS),
            runner_auto: Some(Value::from(ENGINE_AUTO_STEPS)),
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
            default: Value::from(MODEL_DEFAULT_GUIDANCE),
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
            default: Value::from(MODEL_DEFAULT_SHIFT),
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
            depends_on: &["task_type", "language"],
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
            depends_on: &["task_type", "language"],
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
            depends_on: &["task_type", "language"],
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
            depends_on: &["task_type", "language"],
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
            depends_on: &["task_type", "language"],
        },
    ]
}

/// ACE-Step 1.5 SFT, including every supported GGUF precision.
pub fn profile() -> AceProfile {
    AceProfile {
        family: FAMILY,
        turbo: false,
        engine_auto_steps: ENGINE_AUTO_STEPS,
        catalog_recommended_steps: CATALOG_RECOMMENDED_STEPS,
        engine_auto_shift: ENGINE_AUTO_SHIFT,
        engine_auto_guidance: ENGINE_AUTO_GUIDANCE,
        precisions: PRECISIONS,
        optional_lm_families: OPTIONAL_LM_FAMILIES,
        lm_required_for_text2music: true,
        parameters: parameters(),
    }
}

pub fn matches(synthesis: &str) -> bool {
    let name = synthesis.rsplit(['/', '\\']).next().unwrap_or(synthesis);
    name.starts_with("acestep-v15-sft-") && name.ends_with(".gguf")
}

pub fn precision(synthesis: &str) -> Option<&'static str> {
    let name = synthesis
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(synthesis)
        .strip_prefix("acestep-v15-sft-")?
        .strip_suffix(".gguf")?;
    PRECISIONS.iter().copied().find(|item| *item == name)
}

pub fn recommended_steps(backend: &str) -> u32 {
    if backend.eq_ignore_ascii_case("cpu") {
        CPU_RECOMMENDED_STEPS
    } else {
        CATALOG_RECOMMENDED_STEPS
    }
}

pub fn weight_for(synthesis: &str) -> Option<&'static SftWeight> {
    let name = synthesis.rsplit(['/', '\\']).next().unwrap_or(synthesis);
    WEIGHTS.iter().find(|weight| weight.file == name)
}

/// Modes that skip `/lm` on the pinned ace-server.
pub fn lm_required(task_type: &str) -> bool {
    !matches!(task_type, "cover" | "cover-nofsq" | "repaint" | "extract")
}

fn ace_object(params: &Value) -> Option<&serde_json::Map<String, Value>> {
    params.get("ace").and_then(Value::as_object)
}

fn merged_number(params: &Value, field: &str) -> Option<f64> {
    ace_object(params)
        .and_then(|ace| ace.get(field))
        .or_else(|| params.get(field))
        .and_then(Value::as_f64)
}

fn merged_bool(params: &Value, field: &str) -> Option<bool> {
    ace_object(params)
        .and_then(|ace| ace.get(field))
        .or_else(|| params.get(field))
        .and_then(Value::as_bool)
}

pub fn invents_lyrics(params: &Value) -> bool {
    let lyrics = params["lyrics"].as_str().unwrap_or("").trim();
    lyrics.is_empty() && params["instrumental"] != true
}

/// Values the pinned runner uses when fields are omitted (historical jobs).
pub fn legacy_runner_values(params: &Value, synthesis: &str) -> Value {
    let steps = crate::generation_limits::effective_steps(
        merged_number(params, "inference_steps")
            .and_then(|value| (value > 0.0 && value.is_finite()).then_some(value as u64)),
        synthesis,
    );
    let mut temperature =
        merged_number(params, "lm_temperature").unwrap_or(ENGINE_DEFAULT_LM_TEMPERATURE);
    if invents_lyrics(params) {
        temperature = temperature.min(INVENTED_LYRICS_TEMPERATURE_CAP);
    }
    json!({
        "inference_steps": steps,
        "guidance_scale": merged_number(params, "guidance_scale")
            .filter(|value| *value > 0.0)
            .unwrap_or(ENGINE_AUTO_GUIDANCE),
        "shift": merged_number(params, "shift")
            .filter(|value| *value > 0.0)
            .unwrap_or(ENGINE_AUTO_SHIFT),
        "lm_temperature": temperature,
        "lm_cfg_scale": merged_number(params, "lm_cfg_scale")
            .filter(|value| *value > 0.0)
            .unwrap_or(ENGINE_DEFAULT_LM_CFG),
        "use_cot_caption": merged_bool(params, "use_cot_caption")
            .or_else(|| {
                params
                    .get("keep_caption")
                    .and_then(Value::as_bool)
                    .map(|keep| !keep)
            })
            .unwrap_or(APP_DEFAULT_USE_COT),
    })
}

/// Editor / new-job reset. Catalog 80 steps, not ace-server auto 50.
pub fn model_defaults() -> Value {
    json!({
        "inference_steps": CATALOG_RECOMMENDED_STEPS,
        "guidance_scale": MODEL_DEFAULT_GUIDANCE,
        "shift": MODEL_DEFAULT_SHIFT,
        "lm_temperature": ENGINE_DEFAULT_LM_TEMPERATURE,
        "lm_cfg_scale": ENGINE_DEFAULT_LM_CFG,
        "lm_top_p": ENGINE_DEFAULT_LM_TOP_P,
        "lm_top_k": 0,
        "use_cot_caption": APP_DEFAULT_USE_COT,
    })
}

/// Fill omitted SFT steps with the catalog default so new jobs do not store 50.
pub fn apply_model_defaults(params: &mut Value) {
    let steps = merged_number(params, "inference_steps").unwrap_or(0.0);
    if steps <= 0.0 {
        params["inference_steps"] = json!(CATALOG_RECOMMENDED_STEPS);
    }
    let guidance = merged_number(params, "guidance_scale").unwrap_or(0.0);
    let shift = merged_number(params, "shift").unwrap_or(0.0);
    let ace = params
        .as_object_mut()
        .expect("job params are an object")
        .entry("ace")
        .or_insert_with(|| json!({}));
    let ace = ace.as_object_mut().expect("ace options are an object");
    if guidance <= 0.0 {
        ace.insert("guidance_scale".into(), json!(MODEL_DEFAULT_GUIDANCE));
    }
    if shift <= 0.0 {
        ace.insert("shift".into(), json!(MODEL_DEFAULT_SHIFT));
    }
}

pub fn validate(params: &Value) -> Result<()> {
    validate_runner_values(params)
}

/// Overlay stored SFT fields onto an ace-server JSON body.
pub fn overlay(params: &Value, request: &mut Value) {
    overlay_runner_fields(params, request);
}

/// Keep SFT DiT values after `/lm` so the language model cannot rewrite steps/CFG.
pub fn overlay_synth(forwarded: &Value, request: &mut Value) {
    restore_synth_fields(forwarded, request);
}

pub fn compatible_from(previous_synthesis: &str, params: &Value) -> Value {
    let mut next = if matches(previous_synthesis) {
        json!({
            "inference_steps": merged_number(params, "inference_steps").unwrap_or(CATALOG_RECOMMENDED_STEPS as f64),
            "guidance_scale": merged_number(params, "guidance_scale").filter(|value| *value > 0.0).unwrap_or(MODEL_DEFAULT_GUIDANCE),
            "shift": merged_number(params, "shift").filter(|value| *value > 0.0).unwrap_or(MODEL_DEFAULT_SHIFT),
        })
    } else {
        model_defaults()
    };
    if previous_synthesis.contains("turbo") {
        let steps = next["inference_steps"].as_f64().unwrap_or(0.0);
        if steps <= 8.0 {
            next["inference_steps"] = json!(CATALOG_RECOMMENDED_STEPS);
        }
        if (next["shift"].as_f64().unwrap_or(0.0) - 3.0).abs() < f64::EPSILON {
            next["shift"] = json!(MODEL_DEFAULT_SHIFT);
        }
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_published_precision_matches_and_siblings_do_not() {
        assert_eq!(PRECISIONS.len(), FILES.len());
        for file in FILES {
            assert!(matches(file), "{file}");
            assert!(precision(file).is_some(), "{file}");
            assert!(matches(&format!("/models/{file}")));
        }
        assert_eq!(PRECISIONS.len(), WEIGHTS.len());
        assert_eq!(precision("acestep-v15-sft-Q8_0.gguf"), Some("Q8_0"));
        assert_eq!(
            weight_for("acestep-v15-sft-Q8_0.gguf").unwrap().sha256,
            "17f1984e48aaab27b3eb8ccbf0b754a6656e677884c60ea7003845cfc0059b70"
        );
        assert_eq!(recommended_steps("gpu"), 80);
        assert_eq!(recommended_steps("cpu"), 30);
        assert!(!matches("acestep-v15-base-Q8_0.gguf"));
        assert!(!matches("acestep-v15-sftturbo50-Q8_0.gguf"));
        assert!(!matches("acestep-v15-xl-sft-Q8_0.gguf"));
        assert!(!matches("acestep-v15-turbo-Q8_0.gguf"));
        assert!(!matches("acestep-v15-sft-Q8_0.bin"));
    }

    #[test]
    fn descriptor_pins_catalog_eighty_against_engine_auto_fifty() {
        let profile = profile();
        assert_eq!(profile.family, FAMILY);
        assert!(!profile.turbo);
        assert_eq!(profile.engine_auto_steps, 50);
        assert_eq!(profile.catalog_recommended_steps, 80);
        assert_eq!(profile.engine_auto_shift, 1.0);
        assert_eq!(profile.engine_auto_guidance, 1.0);
        assert_eq!(profile.precisions, PRECISIONS);
        assert!(profile.lm_required_for_text2music);
        assert_eq!(
            profile
                .parameters
                .iter()
                .find(|field| field.id == "inference_steps")
                .unwrap()
                .default,
            json!(80)
        );
        assert_eq!(
            crate::generation_limits::effective_steps(None, "acestep-v15-sft-Q8_0.gguf"),
            50
        );
        assert_eq!(PINNED_REVISION, "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253");
    }

    #[test]
    fn omitted_historical_jobs_keep_engine_autos_not_the_new_catalog_default() {
        let legacy = legacy_runner_values(&json!({}), "acestep-v15-sft-Q8_0.gguf");
        assert_eq!(legacy["inference_steps"], 50);
        assert_eq!(legacy["guidance_scale"], 1.0);
        assert_eq!(legacy["shift"], 1.0);
        assert_eq!(legacy["use_cot_caption"], false);
        let from_keep =
            legacy_runner_values(&json!({"keep_caption": false}), "acestep-v15-sft-Q8_0.gguf");
        assert_eq!(from_keep["use_cot_caption"], true);
    }

    #[test]
    fn new_jobs_store_catalog_eighty_instead_of_ace_server_auto() {
        let mut params = json!({"caption": "piano", "inference_steps": 0});
        apply_model_defaults(&mut params);
        assert_eq!(params["inference_steps"], 80);
        assert_eq!(params["ace"]["guidance_scale"], 1.0);
        assert_eq!(params["ace"]["shift"], 1.0);
        let mut request = json!({"output_format": "wav16"});
        overlay(&params, &mut request);
        assert_eq!(request["guidance_scale"], 1.0);
        assert_eq!(request["shift"], 1.0);
        assert_eq!(request["inference_steps"], 80);
    }

    #[test]
    fn optional_lm_planning_caps_invented_lyrics_and_skips_cover() {
        assert!(lm_required("text2music"));
        assert!(lm_required("lego"));
        assert!(!lm_required("cover"));
        assert!(!lm_required("extract"));
        let invented = legacy_runner_values(
            &json!({"lm_temperature": 1.2, "lyrics": ""}),
            "acestep-v15-sft-Q8_0.gguf",
        );
        assert_eq!(invented["lm_temperature"], 0.85);
        let written = legacy_runner_values(
            &json!({"lm_temperature": 1.2, "lyrics": "[Verse]\nwords"}),
            "acestep-v15-sft-Q8_0.gguf",
        );
        assert_eq!(written["lm_temperature"], 1.2);
    }

    #[test]
    fn explicit_non_defaults_survive_defaults_and_lm_overlay() {
        let mut params = json!({
            "inference_steps": 80,
            "ace": { "guidance_scale": 1.5, "shift": 1.25, "lm_cfg_scale": 3.0 }
        });
        apply_model_defaults(&mut params);
        assert_eq!(params["inference_steps"], 80);
        assert_eq!(params["ace"]["guidance_scale"], 1.5);
        assert_eq!(params["ace"]["lm_cfg_scale"], 3.0);
        validate(&params).unwrap();
        let mut request = json!({"output_format": "wav16"});
        overlay(&params, &mut request);
        let mut synth = json!({"inference_steps": 8, "guidance_scale": 9.9, "audio_codes": "1,2"});
        overlay_synth(&request, &mut synth);
        assert_eq!(synth["inference_steps"], 80);
        assert_eq!(synth["guidance_scale"], 1.5);
        assert!(validate(&json!({"shift": 11.0})).is_err());
    }

    #[test]
    fn switching_from_turbo_replaces_turbo_autos() {
        let next = compatible_from(
            "acestep-v15-turbo-Q8_0.gguf",
            &json!({"inference_steps": 8, "shift": 3.0}),
        );
        assert_eq!(next["inference_steps"], 80);
        assert_eq!(next["shift"], 1.0);
        let kept = compatible_from(
            "acestep-v15-sft-Q5_K_M.gguf",
            &json!({"inference_steps": 8, "shift": 3.0}),
        );
        assert_eq!(kept["inference_steps"], 8.0);
        assert_eq!(kept["shift"], 3.0);
    }
}
