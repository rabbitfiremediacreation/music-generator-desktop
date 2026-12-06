//! MAGNeT Small 30s generation settings for the pinned AudioCraft 1.3.0 CPU runner.
//!
//! Dedicated to GitHub #286 / #258. Shared AudioCraft adapter/runner (#285) and
//! editor/request/DB/catalog (#287) consume this module through the integration
//! patch under `.cache/issue-258/286`.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const PROFILE: &str = "magnet-small-30secs";
pub const PROVIDER: &str = "audiocraft";
pub const AUDIOCRAFT_VERSION: &str = "1.3.0";
pub const AUDIOCRAFT_REVISION: &str = "72cb16f9fb239e9cf03f7bd997198c7d7a67a01c";
pub const DESKTOP_RUNTIME: &str = "72cb16f9fb239e9cf03f7bd997198c7d7a67a01c+desktop.1";
pub const CHECKPOINT_REVISION: &str = "7d62a3ef839d51abb5f087ac72732d6f45301460";
pub const PRECISION: &str = "PyTorch";
pub const DEVICE: &str = "cpu";

pub const DURATION_SECONDS: f64 = 30.0;
pub const CODEBOOK_STAGES: usize = 4;
pub const SAMPLE_RATE: u32 = 32_000;
pub const CODEC_FRAME_RATE: u32 = 50;
pub const MAX_SEED: u32 = u32::MAX;
pub const MAX_STAGE_STEPS: u32 = 200;
pub const MAX_TEMPERATURE: f64 = 20.0;
pub const MAX_CFG: f64 = 50.0;

pub const DEFAULT_USE_SAMPLING: bool = true;
pub const DEFAULT_TOP_K: i32 = 0;
pub const DEFAULT_TOP_P: f64 = 0.9;
pub const DEFAULT_TEMPERATURE: f64 = 3.0;
pub const DEFAULT_MAX_CFG_COEF: f64 = 10.0;
pub const DEFAULT_MIN_CFG_COEF: f64 = 1.0;
pub const DEFAULT_DECODING_STEPS: [u32; CODEBOOK_STAGES] = [20, 10, 10, 10];
pub const DEFAULT_SPAN_ARRANGEMENT: &str = "nonoverlap";
pub const RECOMMENDED_30S_DECODING_STEPS: [u32; CODEBOOK_STAGES] = [60, 10, 10, 10];
pub const RECOMMENDED_30S_SPAN: &str = "stride1";
pub const SPAN_ARRANGEMENTS: &[&str] = &["nonoverlap", "stride1"];

pub fn matches(synthesis: &str) -> bool {
    file_name(synthesis) == PROFILE
}

pub fn matches_selection(provider: &str, synthesis: &str) -> bool {
    provider == PROVIDER && matches(synthesis)
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// Nested `params.magnet` payload stored with a job. Duration and seed stay on the parent request.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MagnetOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_sampling: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_cfg_coef: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_cfg_coef: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub decoding_steps: Option<Vec<u32>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub span_arrangement: Option<String>,
}

/// Editor/request values. Omitted fields keep MAGNeT.__init__ / set_generation_params defaults.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Requested {
    #[serde(flatten)]
    pub magnet: MagnetOptions,
    pub duration: f64,
    pub seed: i64,
}

/// Values MAGNeT.set_generation_params actually receives.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Effective {
    pub use_sampling: bool,
    pub top_k: i32,
    pub top_p: f64,
    pub temperature: f64,
    pub max_cfg_coef: f64,
    pub min_cfg_coef: f64,
    pub decoding_steps: [u32; CODEBOOK_STAGES],
    pub span_arrangement: String,
}

pub fn defaults() -> Effective {
    Effective {
        use_sampling: DEFAULT_USE_SAMPLING,
        top_k: DEFAULT_TOP_K,
        top_p: DEFAULT_TOP_P,
        temperature: DEFAULT_TEMPERATURE,
        max_cfg_coef: DEFAULT_MAX_CFG_COEF,
        min_cfg_coef: DEFAULT_MIN_CFG_COEF,
        decoding_steps: DEFAULT_DECODING_STEPS,
        span_arrangement: DEFAULT_SPAN_ARRANGEMENT.into(),
    }
}

fn finite_range(value: Option<f64>, min: f64, max: f64) -> bool {
    value.is_none_or(|n| n.is_finite() && (min..=max).contains(&n))
}

fn parse_steps(value: &Value) -> Option<Vec<u32>> {
    match value {
        Value::Array(items) => {
            let steps: Option<Vec<u32>> = items
                .iter()
                .map(|item| item.as_u64().and_then(|n| u32::try_from(n).ok()))
                .collect();
            steps
        }
        Value::String(text) => text
            .split(',')
            .map(|part| part.trim().parse::<u32>().ok())
            .collect(),
        _ => None,
    }
}

impl MagnetOptions {
    pub fn validate(&self) -> Result<(), String> {
        if self.top_k.is_some_and(|n| n < 0) {
            return Err("magnet_invalid_top_k".into());
        }
        if !finite_range(self.top_p, 0.0, 1.0) {
            return Err("magnet_invalid_top_p".into());
        }
        if !finite_range(self.temperature, 0.0, MAX_TEMPERATURE) {
            return Err("magnet_invalid_temperature".into());
        }
        if !finite_range(self.max_cfg_coef, 0.0, MAX_CFG) {
            return Err("magnet_invalid_max_cfg_coef".into());
        }
        if !finite_range(self.min_cfg_coef, 0.0, MAX_CFG) {
            return Err("magnet_invalid_min_cfg_coef".into());
        }
        if let (Some(min_cfg), Some(max_cfg)) = (self.min_cfg_coef, self.max_cfg_coef) {
            if min_cfg > max_cfg {
                return Err("magnet_invalid_cfg_anneal".into());
            }
        }
        if let Some(steps) = &self.decoding_steps {
            if steps.len() != CODEBOOK_STAGES
                || steps
                    .iter()
                    .any(|step| !(1..=MAX_STAGE_STEPS).contains(step))
            {
                return Err("magnet_invalid_decoding_steps".into());
            }
        }
        if self
            .span_arrangement
            .as_deref()
            .is_some_and(|span| !SPAN_ARRANGEMENTS.contains(&span))
        {
            return Err("magnet_invalid_span_arrangement".into());
        }
        Ok(())
    }
}

impl Requested {
    pub fn from_params(params: &Value) -> Self {
        let magnet = params.get("magnet").cloned().unwrap_or(Value::Null);
        Self {
            magnet: MagnetOptions {
                use_sampling: magnet.get("use_sampling").and_then(Value::as_bool),
                top_k: magnet
                    .get("top_k")
                    .and_then(Value::as_i64)
                    .and_then(|n| i32::try_from(n).ok()),
                top_p: magnet.get("top_p").and_then(Value::as_f64),
                temperature: magnet.get("temperature").and_then(Value::as_f64),
                max_cfg_coef: magnet.get("max_cfg_coef").and_then(Value::as_f64),
                min_cfg_coef: magnet.get("min_cfg_coef").and_then(Value::as_f64),
                decoding_steps: magnet.get("decoding_steps").and_then(parse_steps),
                span_arrangement: magnet
                    .get("span_arrangement")
                    .and_then(Value::as_str)
                    .map(str::to_string),
            },
            duration: params["duration"].as_f64().unwrap_or_default(),
            seed: params["seed"].as_i64().unwrap_or(-1),
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.duration != DURATION_SECONDS {
            return Err("magnet_invalid_duration".into());
        }
        if self.seed < 0 || self.seed > i64::from(MAX_SEED) {
            return Err("magnet_invalid_seed".into());
        }
        self.magnet.validate()
    }

    pub fn effective(&self) -> Result<Effective, String> {
        self.validate()?;
        let defaults = defaults();
        let decoding_steps = match &self.magnet.decoding_steps {
            Some(steps) => [steps[0], steps[1], steps[2], steps[3]],
            None => defaults.decoding_steps,
        };
        Ok(Effective {
            use_sampling: self.magnet.use_sampling.unwrap_or(defaults.use_sampling),
            top_k: self.magnet.top_k.unwrap_or(defaults.top_k),
            top_p: self.magnet.top_p.unwrap_or(defaults.top_p),
            temperature: self.magnet.temperature.unwrap_or(defaults.temperature),
            max_cfg_coef: self.magnet.max_cfg_coef.unwrap_or(defaults.max_cfg_coef),
            min_cfg_coef: self.magnet.min_cfg_coef.unwrap_or(defaults.min_cfg_coef),
            decoding_steps,
            span_arrangement: self
                .magnet
                .span_arrangement
                .clone()
                .unwrap_or(defaults.span_arrangement),
        })
    }
}

impl Effective {
    /// Public MAGNeT.set_generation_params keyword names. Temperature is stored as `temp`.
    pub fn generation_kwargs(&self) -> Value {
        json!({
            "use_sampling": self.use_sampling,
            "top_k": self.top_k,
            "top_p": self.top_p,
            "temperature": self.temperature,
            "max_cfg_coef": self.max_cfg_coef,
            "min_cfg_coef": self.min_cfg_coef,
            "decoding_steps": self.decoding_steps,
            "span_arrangement": self.span_arrangement,
        })
    }

    pub fn cli_flags(&self) -> Vec<String> {
        vec![
            "--use-sampling".into(),
            if self.use_sampling { "true" } else { "false" }.into(),
            "--temperature".into(),
            self.temperature.to_string(),
            "--top-k".into(),
            self.top_k.to_string(),
            "--top-p".into(),
            self.top_p.to_string(),
            "--max-cfg-coef".into(),
            self.max_cfg_coef.to_string(),
            "--min-cfg-coef".into(),
            self.min_cfg_coef.to_string(),
            "--decoding-steps".into(),
            self.decoding_steps
                .iter()
                .map(u32::to_string)
                .collect::<Vec<_>>()
                .join(","),
            "--span-arrangement".into(),
            self.span_arrangement.clone(),
        ]
    }
}

/// Snapshot resolved MAGNeT fields onto a stored job without dropping history.
pub fn persist_effective(params: &mut Value) -> Result<Effective, String> {
    let effective = Requested::from_params(params).effective()?;
    params["duration"] = json!(DURATION_SECONDS);
    params["magnet"] = json!({
        "use_sampling": effective.use_sampling,
        "top_k": effective.top_k,
        "top_p": effective.top_p,
        "temperature": effective.temperature,
        "max_cfg_coef": effective.max_cfg_coef,
        "min_cfg_coef": effective.min_cfg_coef,
        "decoding_steps": effective.decoding_steps,
        "span_arrangement": effective.span_arrangement,
    });
    Ok(effective)
}

/// CLI the shared AudioCraft runner should receive for MAGNeT Small 30s.
pub fn runner_argv(models_dir: &str, params: &Value) -> Result<Vec<String>, String> {
    let requested = Requested::from_params(params);
    let effective = requested.effective()?;
    let prompt = params["caption"]
        .as_str()
        .or_else(|| params["prompt"].as_str())
        .unwrap_or_default();
    if prompt.trim().is_empty() || prompt.contains('\0') {
        return Err("magnet_invalid_prompt".into());
    }
    let mut argv = vec![
        "--profile".into(),
        PROFILE.into(),
        "--models-dir".into(),
        models_dir.into(),
        format!("--prompt={prompt}"),
        "--duration".into(),
        DURATION_SECONDS.to_string(),
        "--seed".into(),
        requested.seed.to_string(),
    ];
    argv.extend(effective.cli_flags());
    Ok(argv)
}

/// Editor → job → runner regression: temperature 1.5 and 30s stage counts.
pub fn non_default_regression() -> Requested {
    Requested {
        magnet: MagnetOptions {
            temperature: Some(1.5),
            decoding_steps: Some(RECOMMENDED_30S_DECODING_STEPS.to_vec()),
            span_arrangement: Some(RECOMMENDED_30S_SPAN.into()),
            use_sampling: Some(true),
            top_k: Some(0),
            top_p: Some(0.9),
            max_cfg_coef: Some(10.0),
            min_cfg_coef: Some(1.0),
        },
        duration: DURATION_SECONDS,
        seed: 42,
    }
}
