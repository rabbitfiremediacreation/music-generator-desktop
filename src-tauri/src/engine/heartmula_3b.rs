//! HeartMuLa 3B (non-HNY) Q8_0 and F16 packages for GitHub #280.
//!
//! Sampling is implemented in the shared audio.cpp adapter (#279). This module
//! owns the earlier 3B GGUF pins, their limits, and the runner-boundary
//! regression for a changed temperature on both precisions.
use super::heartmula::{
    model_package, persist_effective_params, Request, DEFAULT_CODEC_DURATION_SEC,
    DEFAULT_CODEC_GUIDANCE_SCALE, DEFAULT_GUIDANCE_SCALE, DEFAULT_NUM_INFERENCE_STEPS,
    DEFAULT_TOP_K, PINNED_RUNTIME_REVISION,
};
use crate::{
    catalog::{self, Selection},
    error::Result,
};
use serde_json::Value;
use std::path::Path;

pub const SYNTHESIS_Q8_0: &str = "heartmula-oss-3b-q8_0";
pub const SYNTHESIS_F16: &str = "heartmula-oss-3b-f16";
pub const PACKAGE_Q8_0: &str = "heartmula-gguf/HeartMuLa-oss-3B-Q8_0.gguf";
pub const PACKAGE_F16: &str = "heartmula-gguf/HeartMuLa-oss-3B-F16.gguf";
pub const MIN_DURATION_SECONDS: u32 = 5;
pub const MAX_DURATION_SECONDS: u32 = 240;
pub const LEGACY_MAX_DURATION_SECONDS: u32 = 30;
pub const CHANGED_TEMPERATURE: f64 = 0.8;

pub fn is_three_b(synthesis: &str) -> bool {
    matches!(synthesis, SYNTHESIS_Q8_0 | SYNTHESIS_F16)
}

pub fn package(synthesis: &str) -> Option<&'static str> {
    match synthesis {
        SYNTHESIS_Q8_0 => Some(PACKAGE_Q8_0),
        SYNTHESIS_F16 => Some(PACKAGE_F16),
        _ => None,
    }
}

pub fn launcher_args(model: &Path, params: &Value) -> Result<Vec<String>> {
    Ok(Request::from_params(params)?.arguments(model, None, "metal"))
}

/// Lines the audio.cpp launcher patch echoes for HeartMuLa request options.
pub fn request_log_lines(args: &[String]) -> Vec<String> {
    args.windows(2)
        .filter(|pair| pair[0] == "--request-option")
        .map(|pair| format!("heartmula_request {}", pair[1]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::admission::validate_saved_profile;
    use serde_json::json;

    fn vocal_params(heartmula: Value) -> Value {
        let mut params = json!({
            "lyrics": "[Verse]\nStraßenlichter im Regen",
            "style": " pop, , drums  , warm vocals ",
            "duration": 24.0,
            "seed": 7u32,
        });
        if !heartmula.is_null() {
            params["heartmula"] = heartmula;
        }
        params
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

    #[test]
    fn three_b_precisions_are_expert_gguf_packages_on_the_pinned_runtime() {
        let catalog = catalog::catalog();
        for (synthesis, expected, ram, precision) in [
            (SYNTHESIS_Q8_0, PACKAGE_Q8_0, 16_106_127_360u64, "Q8_0"),
            (SYNTHESIS_F16, PACKAGE_F16, 20_401_094_656u64, "F16"),
        ] {
            let selection = Selection {
                provider: "heartmula".into(),
                synthesis: synthesis.into(),
                language: String::new(),
            };
            let profile = catalog.profile(&selection).unwrap();
            let asset = catalog::required(&selection).unwrap().remove(0);
            assert!(is_three_b(synthesis));
            assert_eq!(package(synthesis), Some(expected));
            assert_eq!(model_package(profile).unwrap().as_deref(), Some(expected));
            assert_eq!(profile.name, "HeartMuLa 3B");
            assert!(profile.expert_only);
            assert_eq!(profile.estimated_ram_bytes, ram);
            assert_eq!(profile.capabilities.min_duration, MIN_DURATION_SECONDS);
            assert_eq!(profile.capabilities.max_duration, MAX_DURATION_SECONDS);
            assert_eq!(profile.capabilities.max_variants, 1);
            assert!(profile.capabilities.lyrics_required);
            assert!(!profile.capabilities.prompt);
            assert!(profile.capabilities.instrumental);
            assert!(profile.capabilities.instrumental_experimental);
            assert_eq!(profile.files, vec![expected.to_string()]);
            assert_eq!(profile.runtime.revision, PINNED_RUNTIME_REVISION);
            assert_eq!(profile.runtime.name, "audio.cpp v0.9.5");
            assert_eq!(asset.family, "heartmula-oss-3b");
            assert_eq!(asset.precision, precision);
            assert_eq!(asset.file, expected);
        }
        assert!(!is_three_b("heartmula-oss-3b-hny"));
        assert!(!is_three_b("heartmula-oss-3b-hny-q8_0"));
    }

    #[test]
    fn changed_temperature_reaches_the_launcher_for_both_three_b_packages() {
        let params = vocal_params(json!({ "temperature": CHANGED_TEMPERATURE }));
        for package in [PACKAGE_Q8_0, PACKAGE_F16] {
            let args = launcher_args(Path::new(package), &params).unwrap();
            assert!(args.windows(2).any(|pair| pair == ["--model", package]));
            assert_eq!(request_value(&args, "temperature"), "0.8");
            assert_eq!(request_value(&args, "tags"), "pop,drums,warm vocals");
            assert_eq!(request_value(&args, "duration_sec"), "24");
            assert_eq!(request_value(&args, "top_k"), "50");
            assert_eq!(request_value(&args, "guidance_scale"), "1.5");
            assert_eq!(request_value(&args, "num_inference_steps"), "10");
            assert!(args.windows(2).any(|pair| pair == ["--seed", "7"]));
            assert!(args
                .windows(2)
                .any(|pair| pair == ["--session-option", "heartmula.mem_saver=true"]));
            assert!(!args.iter().any(|arg| arg == "--model-spec-override"));
            assert!(request_log_lines(&args).contains(&"heartmula_request temperature=0.8".into()));
        }
    }

    #[test]
    fn omitted_sampling_restores_legacy_runner_defaults_on_three_b() {
        let args = launcher_args(Path::new(PACKAGE_Q8_0), &vocal_params(Value::Null)).unwrap();
        assert_eq!(request_value(&args, "temperature"), "1");
        assert_eq!(request_value(&args, "top_k"), DEFAULT_TOP_K.to_string());
        assert_eq!(
            request_value(&args, "guidance_scale"),
            DEFAULT_GUIDANCE_SCALE.to_string()
        );
        assert_eq!(
            request_value(&args, "codec_duration_sec"),
            DEFAULT_CODEC_DURATION_SEC.to_string()
        );
        assert_eq!(
            request_value(&args, "num_inference_steps"),
            DEFAULT_NUM_INFERENCE_STEPS.to_string()
        );
        assert_eq!(
            request_value(&args, "codec_guidance_scale"),
            DEFAULT_CODEC_GUIDANCE_SCALE.to_string()
        );
        assert_eq!(request_value(&args, "infinite_mode"), "false");
        assert!(!request_log_lines(&args)
            .iter()
            .any(|line| line.starts_with("heartmula_request text_chunk_size=")));
    }

    #[test]
    fn persist_fills_three_b_defaults_and_keeps_a_changed_temperature() {
        let mut params = vocal_params(json!({ "temperature": CHANGED_TEMPERATURE }));
        persist_effective_params(&mut params).unwrap();
        assert_eq!(params["heartmula"]["temperature"], CHANGED_TEMPERATURE);
        assert_eq!(params["heartmula"]["top_k"], 50);
        assert_eq!(params["heartmula"]["num_inference_steps"], 10);
        assert_eq!(params["heartmula"]["mem_saver"], true);
        let args = launcher_args(Path::new(PACKAGE_F16), &params).unwrap();
        assert_eq!(request_value(&args, "temperature"), "0.8");
        assert_eq!(request_value(&args, "top_k"), "50");
    }

    #[test]
    fn three_b_jobs_saved_with_the_thirty_second_cap_still_retry() {
        for synthesis in [SYNTHESIS_Q8_0, SYNTHESIS_F16] {
            let selection = Selection {
                provider: "heartmula".into(),
                synthesis: synthesis.into(),
                language: String::new(),
            };
            let mut pins =
                serde_json::to_value(catalog::generation_profile(&selection).unwrap()).unwrap();
            pins["capabilities"]["max_duration"] = LEGACY_MAX_DURATION_SECONDS.into();
            let mut params = json!({
                "generation_profile": pins,
                "duration": f64::from(LEGACY_MAX_DURATION_SECONDS),
            });
            validate_saved_profile(&selection, &params).unwrap();
            params["duration"] = 30.01.into();
            assert!(validate_saved_profile(&selection, &params).is_err());
        }
    }
}
#[test]
fn queued_description_and_style_reach_every_heartmula_checkpoint_as_tags() {
    use super::conditioning_tests::{each_profile, option, LYRICS};
    let cases = [
        "Slowly builds。",
        "爵士,cello",
        "爵士,cello,Slowly builds。",
    ];
    each_profile("heartmula", cases, |_, params, expected| {
        let args = super::heartmula::Request::from_params(params)
            .unwrap()
            .arguments(std::path::Path::new("model"), None, "metal");
        assert!(args.contains(&format!("tags={expected}")));
        assert_eq!(option(&args, "--lyrics"), LYRICS);
        assert_eq!(params["model_input"], expected);
    });
}
