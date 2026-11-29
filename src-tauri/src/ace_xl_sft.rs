//! ACE-Step 1.5 XL-SFT (`acestep-v15-xl-sft`) generation contract for GitHub #276.
//!
//! Unique to this family: engine auto steps 50 / shift 1.0, catalog GPU
//! recommendation 80, optional LM CoT planning. Common ACE-Step HTTP
//! transport belongs to #268; shared editor/request/catalog/DB to #287.
//! This module is the XL-SFT source of truth until those issues wire it in.

use serde_json::{json, Map, Value};

pub const FAMILY: &str = "acestep-v15-xl-sft";
pub const PROVIDER: &str = "ace-step";
pub const PINNED_RUNTIME_SOURCE: &str = "https://github.com/ServeurpersoCom/acestep.cpp";
pub const PINNED_RUNTIME_REVISION: &str = "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253";
pub const PINNED_RUNTIME_TAG: &str = "b7ba6d9-sandbox2-steps200";
pub const PINNED_WINDOWS_RUNTIME_REVISION: &str = "6013134c136d9fb4e970cf690e76925be9553da0";
pub const CATALOG_WEIGHTS_REVISION: &str = "666ac70204440867d8c01ba4b119cc79c95b370a";

pub const ENGINE_AUTO_STEPS: u32 = 50;
pub const CATALOG_RECOMMENDED_STEPS: u32 = 80;
pub const CPU_RECOMMENDED_STEPS: u32 = 30;
pub const MIN_STEPS: u32 = 1;
pub const MAX_STEPS: u32 = 200;
pub const MIN_DURATION: f64 = 10.0;
pub const MAX_DURATION: f64 = 600.0;
pub const MAX_EXTENDED_DURATION: f64 = 900.0;

pub const AUTO_GUIDANCE: f64 = 1.0;
pub const AUTO_SHIFT: f64 = 1.0;
pub const DEFAULT_LM_TEMPERATURE: f64 = 0.85;
pub const INVENTED_LYRICS_TEMPERATURE_CAP: f64 = 0.85;
pub const DEFAULT_LM_CFG: f64 = 2.0;
pub const DEFAULT_LM_TOP_P: f64 = 0.9;
pub const DEFAULT_LM_TOP_K: i64 = 0;
pub const DEFAULT_SOLVER: &str = "euler";
pub const DEFAULT_LM_MODE: &str = "generate";
pub const DEFAULT_OUTPUT_FORMAT: &str = "wav16";
pub const APP_PEAK_CLIP: i64 = 0;
pub const DEFAULT_STORK_SUBSTEPS: i64 = 10;
pub const IS_TURBO: bool = false;

pub const SOLVERS: &[&str] = &["euler", "sde", "dpm3m", "stork4"];
pub const LM_MODES: &[&str] = &["generate", "inspire", "format"];
pub const OPTIONAL_LM_FAMILIES: &[&str] = &[
    "acestep-5Hz-lm-0.6B",
    "acestep-5Hz-lm-1.7B",
    "acestep-5Hz-lm-4B",
];

pub const PRECISIONS: &[XlSftWeight] = &[
    XlSftWeight {
        precision: "BF16",
        file: "acestep-v15-xl-sft-BF16.gguf",
        sha256: "c998effb0c3b447202c49242fd9ebf55ea7afccf766d4b4dd4ecedaed92bcbbb",
        estimated_bytes: 9_978_530_784,
    },
    XlSftWeight {
        precision: "Q4_K_M",
        file: "acestep-v15-xl-sft-Q4_K_M.gguf",
        sha256: "fa144d3ea8a892a11a43753070e40bb2105c5bfddb57c99d542fda22297bb1b5",
        estimated_bytes: 2_989_922_656,
    },
    XlSftWeight {
        precision: "Q5_K_M",
        file: "acestep-v15-xl-sft-Q5_K_M.gguf",
        sha256: "e7c5fdfa5075d666def2585b76f6537bba478ceedc54eec4d041538ce2fe3842",
        estimated_bytes: 3_527_566_432,
    },
    XlSftWeight {
        precision: "Q6_K",
        file: "acestep-v15-xl-sft-Q6_K.gguf",
        sha256: "b7af16f54b3181c5f0e4558410245cfa4d73dd2f0635cd7d14a76668fc49660c",
        estimated_bytes: 4_098_812_960,
    },
    XlSftWeight {
        precision: "Q8_0",
        file: "acestep-v15-xl-sft-Q8_0.gguf",
        sha256: "d7b06fadab214375ef5ebcfa44bf4a10489ea364b119f5b9ecbcd870408bdab9",
        estimated_bytes: 5_305_828_704,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct XlSftWeight {
    pub precision: &'static str,
    pub file: &'static str,
    pub sha256: &'static str,
    pub estimated_bytes: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AceXlSftControls {
    pub inference_steps: u32,
    pub lm_temperature: f64,
    pub guidance_scale: f64,
    pub shift: f64,
    pub lm_cfg_scale: f64,
    pub lm_top_p: f64,
    pub lm_top_k: i64,
    pub solver: String,
    pub stork_substeps: i64,
    pub use_cot_caption: bool,
    pub lm_mode: String,
}

impl AceXlSftControls {
    /// New-job GPU defaults: catalog recommendation 80, runner autos resolved.
    pub fn gpu_defaults() -> Self {
        Self {
            inference_steps: CATALOG_RECOMMENDED_STEPS,
            lm_temperature: DEFAULT_LM_TEMPERATURE,
            guidance_scale: AUTO_GUIDANCE,
            shift: AUTO_SHIFT,
            lm_cfg_scale: DEFAULT_LM_CFG,
            lm_top_p: DEFAULT_LM_TOP_P,
            lm_top_k: DEFAULT_LM_TOP_K,
            solver: DEFAULT_SOLVER.into(),
            stork_substeps: DEFAULT_STORK_SUBSTEPS,
            use_cot_caption: false,
            lm_mode: DEFAULT_LM_MODE.into(),
        }
    }

    pub fn cpu_defaults() -> Self {
        Self {
            inference_steps: CPU_RECOMMENDED_STEPS,
            ..Self::gpu_defaults()
        }
    }
}

/// True for `acestep-v15-xl-sft-*` only. Standard SFT and XL-SFTTURBO50 stay out.
pub fn is_xl_sft_synthesis(file: &str) -> bool {
    let name = file_name(file);
    name.starts_with("acestep-v15-xl-sft-") && name.ends_with(".gguf")
}

pub fn precision_for(file: &str) -> Option<&'static str> {
    PRECISIONS
        .iter()
        .find(|weight| file_name(file) == weight.file)
        .map(|weight| weight.precision)
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

pub fn recommended_steps(backend: &str) -> u32 {
    if backend.eq_ignore_ascii_case("cpu") {
        CPU_RECOMMENDED_STEPS
    } else {
        CATALOG_RECOMMENDED_STEPS
    }
}

/// Engine auto when the request omits steps or stores 0. XL-SFT is never turbo.
pub fn engine_steps(requested: Option<u64>) -> u32 {
    match requested.filter(|steps| *steps > 0) {
        Some(steps) => steps.min(u64::from(MAX_STEPS)) as u32,
        None => ENGINE_AUTO_STEPS,
    }
}

/// LM compose runs for text-to-music. Cover/lego reuse existing codes or audio.
pub fn lm_applies(task_type: Option<&str>) -> bool {
    !matches!(
        task_type.unwrap_or("text2music"),
        "cover" | "cover-nofsq" | "lego"
    )
}

pub fn validate(controls: &AceXlSftControls) -> Result<(), String> {
    if !(MIN_STEPS..=MAX_STEPS).contains(&controls.inference_steps) {
        return Err(format!(
            "ACE-Step XL-SFT supports {MIN_STEPS} to {MAX_STEPS} diffusion steps"
        ));
    }
    if !controls.lm_temperature.is_finite() || !(0.0..=3.0).contains(&controls.lm_temperature) {
        return Err("ACE-Step XL-SFT language-model temperature must be between 0 and 3".into());
    }
    if !controls.guidance_scale.is_finite() || !(0.0..=10.0).contains(&controls.guidance_scale) {
        return Err("ACE-Step XL-SFT guidance_scale must be between 0 (auto) and 10".into());
    }
    if !controls.shift.is_finite() || !(0.0..=10.0).contains(&controls.shift) {
        return Err("ACE-Step XL-SFT shift must be between 0 (auto) and 10".into());
    }
    if !controls.lm_cfg_scale.is_finite() || !(0.0..=10.0).contains(&controls.lm_cfg_scale) {
        return Err("ACE-Step XL-SFT lm_cfg_scale must be between 0 and 10".into());
    }
    if !controls.lm_top_p.is_finite() || !(controls.lm_top_p > 0.0 && controls.lm_top_p <= 1.0) {
        return Err("ACE-Step XL-SFT lm_top_p must be in (0, 1]".into());
    }
    if !(0..=10_000).contains(&controls.lm_top_k) {
        return Err("ACE-Step XL-SFT lm_top_k must be 0 (disabled) or a positive integer".into());
    }
    if !SOLVERS.contains(&controls.solver.as_str()) {
        return Err(format!(
            "ACE-Step XL-SFT solver must be one of {}",
            SOLVERS.join(", ")
        ));
    }
    if controls.solver == "stork4" && !(1..=64).contains(&controls.stork_substeps) {
        return Err("ACE-Step XL-SFT stork_substeps must be between 1 and 64".into());
    }
    if !LM_MODES.contains(&controls.lm_mode.as_str()) {
        return Err("ACE-Step XL-SFT lm_mode must be generate, inspire or format".into());
    }
    Ok(())
}

fn merged_params(params: &Value) -> Value {
    let mut merged = params.clone();
    if let Some(object) = params.get("ace").and_then(Value::as_object) {
        if let Some(target) = merged.as_object_mut() {
            for (key, value) in object {
                target.entry(key.clone()).or_insert_with(|| value.clone());
            }
        }
    }
    if merged
        .get("guidance_scale")
        .and_then(Value::as_f64)
        .is_none()
    {
        if let Some(cfg) = merged.get("cfg_scale").cloned() {
            if let Some(target) = merged.as_object_mut() {
                target.insert("guidance_scale".into(), cfg);
            }
        }
    }
    merged
}

/// Restore editor values from a saved job. Missing extras keep the runner's
/// historical autos, not today's catalog recommendation of 80 steps.
pub fn restore(params: &Value) -> AceXlSftControls {
    let source = merged_params(params);
    AceXlSftControls {
        inference_steps: engine_steps(source["inference_steps"].as_u64()),
        lm_temperature: source["lm_temperature"]
            .as_f64()
            .filter(|n| n.is_finite())
            .unwrap_or(DEFAULT_LM_TEMPERATURE),
        guidance_scale: positive_or(source["guidance_scale"].as_f64(), AUTO_GUIDANCE),
        shift: positive_or(source["shift"].as_f64(), AUTO_SHIFT),
        lm_cfg_scale: source["lm_cfg_scale"]
            .as_f64()
            .filter(|n| n.is_finite() && *n > 0.0)
            .unwrap_or(DEFAULT_LM_CFG),
        lm_top_p: source["lm_top_p"]
            .as_f64()
            .filter(|n| n.is_finite() && *n > 0.0)
            .unwrap_or(DEFAULT_LM_TOP_P),
        lm_top_k: source["lm_top_k"].as_i64().unwrap_or(DEFAULT_LM_TOP_K),
        solver: source["solver"]
            .as_str()
            .filter(|solver| SOLVERS.contains(solver))
            .unwrap_or(DEFAULT_SOLVER)
            .into(),
        stork_substeps: source["stork_substeps"]
            .as_i64()
            .unwrap_or(DEFAULT_STORK_SUBSTEPS),
        use_cot_caption: source["use_cot_caption"]
            .as_bool()
            .unwrap_or_else(|| source["keep_caption"] == false),
        lm_mode: source["lm_mode"]
            .as_str()
            .filter(|mode| LM_MODES.contains(mode))
            .unwrap_or(DEFAULT_LM_MODE)
            .into(),
    }
}

fn positive_or(value: Option<f64>, fallback: f64) -> f64 {
    value
        .filter(|n| n.is_finite() && *n > 0.0)
        .unwrap_or(fallback)
}

/// Effective values stored on the job. Autos are resolved so a later repeat
/// does not pick up a newer catalog recommendation.
pub fn effective(
    controls: &AceXlSftControls,
    invents_lyrics: bool,
) -> Result<AceXlSftControls, String> {
    validate(controls)?;
    let mut stored = controls.clone();
    stored.inference_steps = engine_steps(Some(u64::from(controls.inference_steps)));
    stored.guidance_scale = if controls.guidance_scale <= 0.0 {
        AUTO_GUIDANCE
    } else {
        controls.guidance_scale
    };
    stored.shift = if controls.shift <= 0.0 {
        AUTO_SHIFT
    } else {
        controls.shift
    };
    if invents_lyrics {
        stored.lm_temperature = stored.lm_temperature.min(INVENTED_LYRICS_TEMPERATURE_CAP);
    }
    Ok(stored)
}

pub fn invents_lyrics(params: &Value) -> bool {
    let lyrics = params["lyrics"].as_str().unwrap_or("").trim();
    lyrics.is_empty() && params["instrumental"] != true
}

/// Merge resolved XL-SFT controls into job params for SQLite.
pub fn store_on_job(
    params: &mut Value,
    controls: &AceXlSftControls,
    invents_lyrics: bool,
) -> Result<(), String> {
    let stored = effective(controls, invents_lyrics)?;
    let object = params
        .as_object_mut()
        .ok_or_else(|| "ACE-Step XL-SFT job params must be an object".to_string())?;
    object.insert("inference_steps".into(), json!(stored.inference_steps));
    object.insert("lm_temperature".into(), json!(stored.lm_temperature));
    object.insert("guidance_scale".into(), json!(stored.guidance_scale));
    object.insert("shift".into(), json!(stored.shift));
    object.insert("lm_cfg_scale".into(), json!(stored.lm_cfg_scale));
    object.insert("lm_top_p".into(), json!(stored.lm_top_p));
    object.insert("lm_top_k".into(), json!(stored.lm_top_k));
    object.insert("solver".into(), json!(stored.solver));
    if stored.solver == "stork4" {
        object.insert("stork_substeps".into(), json!(stored.stork_substeps));
    }
    object.insert("use_cot_caption".into(), json!(stored.use_cot_caption));
    object.insert("keep_caption".into(), json!(!stored.use_cot_caption));
    object.insert("lm_mode".into(), json!(stored.lm_mode));
    Ok(())
}

/// Fields the local ace-server actually reads for XL-SFT text2music.
pub fn apply_runner_fields(
    request: &mut Map<String, Value>,
    params: &Value,
    lm_file: &str,
    dit: &str,
) {
    let restored = restore(params);
    let lyrics = params["lyrics"].as_str().unwrap_or("");
    let invents = invents_lyrics(params);
    let temperature = if invents {
        restored.lm_temperature.min(INVENTED_LYRICS_TEMPERATURE_CAP)
    } else {
        restored.lm_temperature
    };
    request.insert("output_format".into(), json!(DEFAULT_OUTPUT_FORMAT));
    request.insert("peak_clip".into(), json!(APP_PEAK_CLIP));
    request.insert("lm_model".into(), json!(lm_file));
    request.insert("synth_model".into(), json!(dit));
    request.insert("task_type".into(), json!("text2music"));
    request.insert("solver".into(), json!(restored.solver));
    request.insert("inference_steps".into(), json!(restored.inference_steps));
    request.insert("guidance_scale".into(), json!(restored.guidance_scale));
    request.insert("shift".into(), json!(restored.shift));
    request.insert("lm_temperature".into(), json!(temperature));
    request.insert("lm_cfg_scale".into(), json!(restored.lm_cfg_scale));
    request.insert("lm_top_p".into(), json!(restored.lm_top_p));
    request.insert("lm_mode".into(), json!(restored.lm_mode));
    if restored.lm_top_k > 0 {
        request.insert("lm_top_k".into(), json!(restored.lm_top_k));
    }
    request.insert("use_cot_caption".into(), json!(restored.use_cot_caption));
    if restored.solver == "stork4" {
        request.insert("stork_substeps".into(), json!(restored.stork_substeps));
    }
    if !lyrics.is_empty() {
        request.insert("lyrics".into(), json!(lyrics));
    }
}

pub fn lm_request(params: &Value, lm_file: &str, dit: &str) -> Result<Value, String> {
    if !is_xl_sft_synthesis(dit) {
        return Err("synthesis file is not ACE-Step 1.5 XL-SFT".into());
    }
    if lm_file.trim().is_empty() {
        return Err("ACE-Step XL-SFT text2music needs a language model".into());
    }
    let mut request = Map::new();
    apply_runner_fields(&mut request, params, lm_file, dit);
    copy_if_present(
        &mut request,
        params,
        &[
            "caption",
            "bpm",
            "duration",
            "keyscale",
            "timesignature",
            "vocal_language",
            "seed",
        ],
    );
    if let Some(seed) = request.get("seed").and_then(Value::as_u64) {
        request.insert("lm_seed".into(), json!(seed as u32));
    }
    Ok(Value::Object(request))
}

/// Overlay the XL-SFT DiT contract onto the LM result before `/synth`.
pub fn synth_request(lm_result: &Value, params: &Value, dit: &str) -> Result<Value, String> {
    if !is_xl_sft_synthesis(dit) {
        return Err("synthesis file is not ACE-Step 1.5 XL-SFT".into());
    }
    let restored = restore(params);
    let mut request = lm_result.clone();
    let object = request
        .as_object_mut()
        .ok_or_else(|| "ACE-Step XL-SFT language-model result must be an object".to_string())?;
    object.insert("inference_steps".into(), json!(restored.inference_steps));
    object.insert("guidance_scale".into(), json!(restored.guidance_scale));
    object.insert("shift".into(), json!(restored.shift));
    object.insert("solver".into(), json!(restored.solver));
    object.insert("synth_model".into(), json!(dit));
    object.insert("output_format".into(), json!(DEFAULT_OUTPUT_FORMAT));
    object.insert("peak_clip".into(), json!(APP_PEAK_CLIP));
    object.remove("effective_inference_steps");
    object.remove("inference_steps_limit");
    if let Some(seed) = params.get("seed") {
        object.insert("seed".into(), seed.clone());
    }
    Ok(request)
}

fn copy_if_present(request: &mut Map<String, Value>, params: &Value, fields: &[&str]) {
    for field in fields {
        if let Some(value) = params
            .get(*field)
            .filter(|value| !value.is_null() && value.as_str() != Some(""))
        {
            request.insert((*field).into(), value.clone());
        }
    }
}

pub fn compatible_on_model_change(
    previous_synthesis: &str,
    previous: &AceXlSftControls,
) -> AceXlSftControls {
    let mut next = previous.clone();
    next.inference_steps = next.inference_steps.clamp(MIN_STEPS, MAX_STEPS);
    let from_turbo = previous_synthesis.contains("turbo");
    if from_turbo {
        if next.inference_steps <= 8 {
            next.inference_steps = CATALOG_RECOMMENDED_STEPS;
        }
        if (next.shift - 3.0).abs() < f64::EPSILON {
            next.shift = AUTO_SHIFT;
        }
    }
    next
}

/// Catalog GPU 80 steps, CFG 1.8, shift 2.5, LM CoT planning on.
pub fn non_default_regression() -> AceXlSftControls {
    let mut controls = AceXlSftControls::gpu_defaults();
    controls.inference_steps = CATALOG_RECOMMENDED_STEPS;
    controls.guidance_scale = 1.8;
    controls.shift = 2.5;
    controls.lm_cfg_scale = 3.0;
    controls.lm_temperature = 0.65;
    controls.use_cot_caption = true;
    controls
}
