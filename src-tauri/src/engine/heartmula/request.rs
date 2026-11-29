//! HeartMuLa request mapping for the pinned audio.cpp v0.9.5 runner.
//!
//! Shared by the Happy New Year profiles (#279) and the earlier 3B GGUFs (#280).
//! Sampling fields live under `params.heartmula`. Missing fields restore the
//! audio.cpp request defaults the previous adapter left implicit. The session
//! option `heartmula.mem_saver=true` stays hardcoded for legacy jobs.
use crate::error::{message, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

pub const PINNED_RUNTIME_REVISION: &str = "61c7838baf1f7f34769b5b7bd369c0d78edf9535";
pub const HNY_SAFETENSORS: &str = "heartmula-oss-3b-hny";
pub const HNY_Q8_0: &str = "heartmula-oss-3b-hny-q8_0";

pub const DEFAULT_TEMPERATURE: f64 = 1.0;
pub const DEFAULT_TOP_K: u32 = 50;
pub const DEFAULT_GUIDANCE_SCALE: f64 = 1.5;
pub const DEFAULT_CODEC_DURATION_SEC: f64 = 29.76;
pub const DEFAULT_NUM_INFERENCE_STEPS: u32 = 10;
pub const DEFAULT_CODEC_GUIDANCE_SCALE: f64 = 1.25;
pub const DEFAULT_INFINITE_MODE: bool = false;
pub const DEFAULT_TEXT_CHUNK_SIZE: u32 = 4096;
pub const DEFAULT_INFINITE_CHUNK_AUDIO_DURATION_MS: u32 = 240_000;
/// Spec default is false. Legacy jobs always launched with memory saver on.
pub const DEFAULT_MEM_SAVER: bool = true;

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct HeartMuLaOverrides {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guidance_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codec_duration_sec: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_inference_steps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codec_guidance_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub infinite_mode: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_chunk_size: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub infinite_chunk_audio_duration_ms: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mem_saver: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HeartMuLaEffective {
    pub temperature: f64,
    pub top_k: u32,
    pub guidance_scale: f64,
    pub codec_duration_sec: f64,
    pub num_inference_steps: u32,
    pub codec_guidance_scale: f64,
    pub infinite_mode: bool,
    pub text_chunk_size: u32,
    pub infinite_chunk_audio_duration_ms: u32,
    pub mem_saver: bool,
}

impl HeartMuLaOverrides {
    pub(crate) fn validate(&self) -> Result<()> {
        if self
            .num_inference_steps
            .is_some_and(|steps| steps > crate::generation_limits::MAX_INFERENCE_STEPS)
        {
            return Err(message("HeartMuLa supports at most 200 codec steps"));
        }
        HeartMuLaEffective::from_overrides(self.clone()).map(|_| ())
    }
}

impl HeartMuLaEffective {
    fn from_overrides(overrides: HeartMuLaOverrides) -> Result<Self> {
        let infinite_mode = overrides.infinite_mode.unwrap_or(DEFAULT_INFINITE_MODE);
        if !infinite_mode
            && (overrides.text_chunk_size.is_some()
                || overrides.infinite_chunk_audio_duration_ms.is_some())
        {
            return Err(message("HeartMuLa text chunks require infinite_mode"));
        }
        Ok(Self {
            temperature: positive_f64(overrides.temperature, DEFAULT_TEMPERATURE, "temperature")?,
            top_k: at_least_one(overrides.top_k, DEFAULT_TOP_K, "top_k")?,
            guidance_scale: positive_f64(
                overrides.guidance_scale,
                DEFAULT_GUIDANCE_SCALE,
                "guidance_scale",
            )?,
            codec_duration_sec: positive_f64(
                overrides.codec_duration_sec,
                DEFAULT_CODEC_DURATION_SEC,
                "codec_duration_sec",
            )?,
            num_inference_steps: at_least_one(
                overrides.num_inference_steps,
                DEFAULT_NUM_INFERENCE_STEPS,
                "num_inference_steps",
            )?,
            codec_guidance_scale: positive_f64(
                overrides.codec_guidance_scale,
                DEFAULT_CODEC_GUIDANCE_SCALE,
                "codec_guidance_scale",
            )?,
            infinite_mode,
            text_chunk_size: at_least_one(
                overrides.text_chunk_size,
                DEFAULT_TEXT_CHUNK_SIZE,
                "text_chunk_size",
            )?,
            infinite_chunk_audio_duration_ms: at_least_one(
                overrides.infinite_chunk_audio_duration_ms,
                DEFAULT_INFINITE_CHUNK_AUDIO_DURATION_MS,
                "infinite_chunk_audio_duration_ms",
            )?,
            mem_saver: overrides.mem_saver.unwrap_or(DEFAULT_MEM_SAVER),
        })
    }
}

pub(crate) struct Request<'a> {
    lyrics: &'a str,
    tags: String,
    duration_sec: f64,
    seed: u32,
    options: HeartMuLaEffective,
}

impl<'a> Request<'a> {
    pub(crate) fn from_params(params: &'a Value) -> Result<Self> {
        let instrumental = params["instrumental"] == true;
        let lyrics = if instrumental {
            "[Intro]\n\n[Verse]\n\n[Chorus]\n\n[Outro]"
        } else {
            params["lyrics"]
                .as_str()
                .filter(|lyrics| !lyrics.trim().is_empty())
                .ok_or_else(|| message("HeartMuLa requires lyrics"))?
        };
        let mut tags = params["style"]
            .as_str()
            .into_iter()
            .flat_map(|style| style.split(','))
            .map(str::trim)
            .filter(|tag| !tag.is_empty())
            .collect::<Vec<_>>()
            .join(",");
        if tags.is_empty() {
            return Err(message("HeartMuLa requires style tags"));
        }
        if instrumental
            && !tags
                .split(',')
                .any(|tag| tag.eq_ignore_ascii_case("instrumental"))
        {
            tags.push_str(",instrumental");
        }
        let duration_sec = params["duration"]
            .as_f64()
            .filter(|seconds| seconds.is_finite() && *seconds > 0.0)
            .ok_or_else(|| message("Missing HeartMuLa duration"))?;
        let seed = params["seed"]
            .as_u64()
            .and_then(|seed| u32::try_from(seed).ok())
            .ok_or_else(|| message("Missing HeartMuLa seed"))?;
        let overrides = match params.get("heartmula") {
            None | Some(Value::Null) => HeartMuLaOverrides::default(),
            Some(value) => serde_json::from_value(value.clone())
                .map_err(|_| message("Invalid HeartMuLa generation options"))?,
        };
        Ok(Self {
            lyrics,
            tags,
            duration_sec,
            seed,
            options: HeartMuLaEffective::from_overrides(overrides)?,
        })
    }

    pub(crate) fn effective(&self) -> &HeartMuLaEffective {
        &self.options
    }

    pub(crate) fn arguments(
        &self,
        model: &Path,
        spec: Option<&Path>,
        backend: &str,
    ) -> Vec<String> {
        let mut args = vec![
            "--log".into(),
            "--task".into(),
            "gen".into(),
            "--family".into(),
            "heartmula".into(),
            "--backend".into(),
            backend.into(),
            "--model".into(),
            model.to_string_lossy().into(),
            "--lyrics".into(),
            self.lyrics.into(),
        ];
        request_option(&mut args, "tags", &self.tags);
        request_option(&mut args, "duration_sec", self.duration_sec);
        request_option(&mut args, "temperature", self.options.temperature);
        request_option(&mut args, "top_k", self.options.top_k);
        request_option(&mut args, "guidance_scale", self.options.guidance_scale);
        request_option(
            &mut args,
            "codec_duration_sec",
            self.options.codec_duration_sec,
        );
        request_option(
            &mut args,
            "num_inference_steps",
            self.options.num_inference_steps,
        );
        request_option(
            &mut args,
            "codec_guidance_scale",
            self.options.codec_guidance_scale,
        );
        request_option(&mut args, "infinite_mode", self.options.infinite_mode);
        if self.options.infinite_mode {
            request_option(&mut args, "text_chunk_size", self.options.text_chunk_size);
            request_option(
                &mut args,
                "infinite_chunk_audio_duration_ms",
                self.options.infinite_chunk_audio_duration_ms,
            );
        }
        args.extend([
            "--session-option".into(),
            format!("heartmula.mem_saver={}", self.options.mem_saver),
            "--seed".into(),
            self.seed.to_string(),
        ]);
        if let Some(spec) = spec {
            args.extend([
                "--model-spec-override".into(),
                spec.to_string_lossy().into(),
            ]);
        }
        args
    }
}

pub(crate) fn persist_effective_params(params: &mut Value) -> Result<()> {
    let request = Request::from_params(params)?;
    let mut stored = serde_json::to_value(request.effective())?;
    if !request.effective().infinite_mode {
        if let Some(object) = stored.as_object_mut() {
            object.remove("text_chunk_size");
            object.remove("infinite_chunk_audio_duration_ms");
        }
    }
    params["heartmula"] = stored;
    Ok(())
}

fn request_option(args: &mut Vec<String>, key: &str, value: impl ToString) {
    args.push("--request-option".into());
    args.push(format!("{key}={}", value.to_string()));
}

fn positive_f64(value: Option<f64>, default: f64, name: &str) -> Result<f64> {
    let value = value.unwrap_or(default);
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(message(format!("Invalid HeartMuLa {name}")))
    }
}

fn at_least_one(value: Option<u32>, default: u32, name: &str) -> Result<u32> {
    let value = value.unwrap_or(default);
    if value >= 1 {
        Ok(value)
    } else {
        Err(message(format!("Invalid HeartMuLa {name}")))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::Path;

    fn args(params: &Value) -> Vec<String> {
        Request::from_params(params).unwrap().arguments(
            Path::new("model folder"),
            Some(Path::new("model_specs")),
            "metal",
        )
    }

    fn request_value<'a>(args: &'a [String], key: &str) -> &'a str {
        let prefix = format!("{key}=");
        args.windows(2)
            .find_map(|pair| {
                (pair[0] == "--request-option" && pair[1].starts_with(&prefix))
                    .then(|| &pair[1][prefix.len()..])
            })
            .unwrap_or_else(|| panic!("missing request option {key}"))
    }

    fn base_params() -> Value {
        json!({
            "lyrics": "[Verse]\nStraßenlichter im Regen",
            "style": " pop, , drums  , warm vocals ",
            "duration": 12.5,
            "seed": u32::MAX,
        })
    }

    #[test]
    fn native_arguments_preserve_vocal_text_seed_and_duration_cap() {
        let lyrics = "[Verse]\nStraßenlichter im Regen";
        let args = args(&base_params());
        assert!(args.windows(2).any(|pair| pair == ["--lyrics", lyrics]));
        assert!(args.windows(2).any(|pair| pair == ["--seed", "4294967295"]));
        assert_eq!(request_value(&args, "duration_sec"), "12.5");
        assert_eq!(request_value(&args, "tags"), "pop,drums,warm vocals");
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--model-spec-override", "model_specs"]));
    }

    #[test]
    fn legacy_jobs_without_heartmula_options_keep_the_pinned_runtime_defaults() {
        let args = args(&base_params());
        assert_eq!(request_value(&args, "temperature"), "1");
        assert_eq!(request_value(&args, "top_k"), "50");
        assert_eq!(request_value(&args, "guidance_scale"), "1.5");
        assert_eq!(request_value(&args, "codec_duration_sec"), "29.76");
        assert_eq!(request_value(&args, "num_inference_steps"), "10");
        assert_eq!(request_value(&args, "codec_guidance_scale"), "1.25");
        assert_eq!(request_value(&args, "infinite_mode"), "false");
        assert!(!args.iter().any(|arg| arg.starts_with("text_chunk_size=")));
        assert!(!args
            .iter()
            .any(|arg| arg.starts_with("infinite_chunk_audio_duration_ms=")));
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--session-option", "heartmula.mem_saver=true"]));
        let effective = Request::from_params(&base_params())
            .unwrap()
            .effective()
            .clone();
        assert_eq!(
            effective,
            HeartMuLaEffective {
                temperature: DEFAULT_TEMPERATURE,
                top_k: DEFAULT_TOP_K,
                guidance_scale: DEFAULT_GUIDANCE_SCALE,
                codec_duration_sec: DEFAULT_CODEC_DURATION_SEC,
                num_inference_steps: DEFAULT_NUM_INFERENCE_STEPS,
                codec_guidance_scale: DEFAULT_CODEC_GUIDANCE_SCALE,
                infinite_mode: DEFAULT_INFINITE_MODE,
                text_chunk_size: DEFAULT_TEXT_CHUNK_SIZE,
                infinite_chunk_audio_duration_ms: DEFAULT_INFINITE_CHUNK_AUDIO_DURATION_MS,
                mem_saver: DEFAULT_MEM_SAVER,
            }
        );
    }

    #[test]
    fn a_non_default_temperature_reaches_the_runner_for_both_hny_precisions() {
        let mut params = base_params();
        params["heartmula"] = json!({"temperature": 0.7});
        for (model, spec) in [
            (Path::new("heartmula"), Some(Path::new("model_specs"))),
            (
                Path::new("heartmula-gguf/HeartMuLa-oss-3B-HNY-Q8_0.gguf"),
                None,
            ),
        ] {
            let args = Request::from_params(&params)
                .unwrap()
                .arguments(model, spec, "metal");
            assert_eq!(request_value(&args, "temperature"), "0.7");
            assert_eq!(request_value(&args, "top_k"), "50");
            assert!(args
                .windows(2)
                .any(|pair| pair == ["--model", model.to_str().unwrap()]));
            assert_eq!(
                spec.is_some(),
                args.iter().any(|arg| arg == "--model-spec-override")
            );
        }
    }

    #[test]
    fn non_default_sampling_and_infinite_mode_reach_the_runner() {
        let mut params = base_params();
        params["heartmula"] = json!({
            "top_k": 20,
            "guidance_scale": 2.25,
            "codec_duration_sec": 15.5,
            "num_inference_steps": 16,
            "codec_guidance_scale": 1.75,
            "infinite_mode": true,
            "text_chunk_size": 2048,
            "infinite_chunk_audio_duration_ms": 120000,
        });
        let args = args(&params);
        assert_eq!(request_value(&args, "top_k"), "20");
        assert_eq!(request_value(&args, "guidance_scale"), "2.25");
        assert_eq!(request_value(&args, "codec_duration_sec"), "15.5");
        assert_eq!(request_value(&args, "num_inference_steps"), "16");
        assert_eq!(request_value(&args, "codec_guidance_scale"), "1.75");
        assert_eq!(request_value(&args, "infinite_mode"), "true");
        assert_eq!(request_value(&args, "text_chunk_size"), "2048");
        assert_eq!(
            request_value(&args, "infinite_chunk_audio_duration_ms"),
            "120000"
        );
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--session-option", "heartmula.mem_saver=true"]));
    }

    #[test]
    fn persist_effective_params_fills_legacy_defaults_without_dropping_inputs() {
        let mut params = base_params();
        persist_effective_params(&mut params).unwrap();
        assert_eq!(params["lyrics"], "[Verse]\nStraßenlichter im Regen");
        assert_eq!(params["heartmula"]["temperature"], 1.0);
        assert_eq!(params["heartmula"]["top_k"], 50);
        assert_eq!(params["heartmula"]["mem_saver"], true);
        assert!(params["heartmula"].get("text_chunk_size").is_none());
        params["heartmula"]["temperature"] = json!(0.7);
        persist_effective_params(&mut params).unwrap();
        assert_eq!(params["heartmula"]["temperature"], 0.7);
        assert_eq!(params["heartmula"]["top_k"], 50);
    }

    #[test]
    fn rejects_non_positive_sampling_values_and_unknown_fields() {
        let params = base_params();
        for (field, value) in [
            ("temperature", json!(0.0)),
            ("temperature", json!(-1.0)),
            ("guidance_scale", json!(0)),
            ("codec_duration_sec", json!(0.0)),
            ("codec_guidance_scale", json!(0.0)),
            ("top_k", json!(0)),
            ("num_inference_steps", json!(0)),
            ("text_chunk_size", json!(0)),
            ("infinite_chunk_audio_duration_ms", json!(0)),
        ] {
            let mut invalid = params.clone();
            invalid["heartmula"] = json!({ field: value });
            assert!(
                Request::from_params(&invalid).is_err(),
                "{field}: {invalid}"
            );
        }
        let mut unknown = params;
        unknown["heartmula"] = json!({"temperature": 0.7, "mystery": 1});
        assert!(Request::from_params(&unknown).is_err());
        let mut chunks_without_mode = base_params();
        chunks_without_mode["heartmula"] = json!({"text_chunk_size": 2048});
        assert!(Request::from_params(&chunks_without_mode).is_err());
    }

    #[test]
    fn request_defaults_match_the_pinned_heartmula_spec_except_legacy_mem_saver() {
        let spec: Value = serde_json::from_str(include_str!(
            "../../../resources/engine/providers/audio.cpp/model_specs/heartmula.json"
        ))
        .unwrap();
        assert_eq!(spec["family"], "heartmula");
        let request = spec["options"]["request"].as_array().unwrap();
        let session = spec["options"]["session"].as_array().unwrap();
        let named = |options: &[Value], name: &str| {
            options
                .iter()
                .find(|option| option["name"] == name)
                .cloned()
                .unwrap_or_else(|| panic!("{name}"))
        };
        assert_eq!(named(request, "temperature")["default"], 1.0);
        assert_eq!(named(request, "top_k")["default"], 50);
        assert_eq!(named(request, "guidance_scale")["default"], 1.5);
        assert_eq!(named(request, "codec_duration_sec")["default"], 29.76);
        assert_eq!(named(request, "num_inference_steps")["default"], 10);
        assert_eq!(named(request, "codec_guidance_scale")["default"], 1.25);
        assert_eq!(named(request, "infinite_mode")["default"], false);
        assert_eq!(named(request, "text_chunk_size")["default"], 4096);
        assert_eq!(
            named(request, "infinite_chunk_audio_duration_ms")["default"],
            240000
        );
        assert_eq!(named(request, "duration_sec")["default"], 120.0);
        assert_eq!(named(session, "mem_saver")["default"], false);
        assert_ne!(DEFAULT_MEM_SAVER, false);
    }
}
