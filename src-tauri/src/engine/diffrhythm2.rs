use super::{native::WavJob, progress::Progress};
use crate::{
    catalog::{FloatRange, IntegerRange},
    error::{message, Result},
    generation_limits::{effective_cfg_scale, effective_configured_steps, MAX_INFERENCE_STEPS},
    types::Settings,
};
use serde_json::{json, Value};
use std::{path::Path, time::Duration};
use tokio_util::sync::CancellationToken;

/// Pinned inference.py defaults. CFM.sample_block_cache itself uses 32 / 1.0.
pub const DEFAULT_STEPS: u32 = 16;
pub const DEFAULT_CFG_STRENGTH: f64 = 2.0;

const STEPS: IntegerRange = IntegerRange {
    min: 1,
    max: MAX_INFERENCE_STEPS,
    default: DEFAULT_STEPS,
};

const CFG: FloatRange = FloatRange {
    min: 0.0,
    max: 10.0,
    default: DEFAULT_CFG_STRENGTH,
    step: Some(0.1),
};

struct Job {
    lyrics: String,
    style: String,
    duration: f64,
    seed: u32,
    steps: u32,
    cfg_strength: f64,
}

impl Job {
    fn from_params(params: &Value) -> Result<Self> {
        let snapshot = serde_json::from_value::<crate::types::GenerateRequest>(params.clone())?;
        let seed =
            u32::try_from(snapshot.seed).map_err(|_| message("Invalid DiffRhythm 2 seed"))?;
        let (steps_range, cfg_range) = ranges(&snapshot);
        if snapshot.inference_steps != 0
            && !(steps_range.min..=steps_range.max).contains(&snapshot.inference_steps)
        {
            return Err(message("diffrhythm2_invalid_options"));
        }
        if snapshot
            .cfg_scale
            .is_some_and(|cfg| !cfg.is_finite() || cfg < cfg_range.min || cfg > cfg_range.max)
        {
            return Err(message("diffrhythm2_invalid_options"));
        }
        Ok(Self {
            lyrics: snapshot.lyrics,
            style: crate::model_conditioning::saved_style(params).to_owned(),
            duration: snapshot.duration,
            seed,
            steps: effective_configured_steps(snapshot.inference_steps, &steps_range),
            cfg_strength: effective_cfg_scale(snapshot.cfg_scale, &cfg_range),
        })
    }

    fn arguments(&self, model_folder: &Path, output: &Path) -> Vec<String> {
        vec![
            "--models".into(),
            model_folder.to_string_lossy().into_owned(),
            "--output".into(),
            output.to_string_lossy().into_owned(),
            format!("--lyrics={}", self.lyrics),
            format!("--style={}", self.style),
            format!("--duration={}", self.duration),
            format!("--seed={}", self.seed),
            format!("--steps={}", self.steps),
            format!("--cfg-strength={}", self.cfg_strength),
        ]
    }
}

fn ranges(request: &crate::types::GenerateRequest) -> (IntegerRange, FloatRange) {
    let capabilities = request
        .model_selection
        .as_ref()
        .and_then(|selection| crate::catalog::capabilities(selection).ok());
    (
        capabilities
            .as_ref()
            .and_then(|caps| caps.step_range().cloned())
            .unwrap_or(STEPS),
        capabilities
            .as_ref()
            .and_then(|caps| caps.cfg_range().cloned())
            .unwrap_or(CFG),
    )
}

pub(crate) async fn generate(
    executable: &Path,
    data_root: &Path,
    settings: &Settings,
    params: &Value,
    cancel: &CancellationToken,
    progress: impl Fn(Progress),
) -> Result<(Vec<u8>, String, Value)> {
    let job = Job::from_params(params)?;
    let timeout = Duration::try_from_secs_f64(settings.timeout_minutes * 60.0)
        .map_err(|_| message("Invalid generation timeout"))?;
    let model_folder = Path::new(&settings.models_dir).join("diffrhythm2");
    let selection = crate::catalog::Selection::from_settings(settings);
    let adapter = crate::lora::saved(
        data_root,
        Path::new(&settings.models_dir),
        &selection,
        params,
    )?;
    if adapter.is_some() && !supports_lora(executable) {
        return Err(message("lora_rebuild_runtime"));
    }
    let (audio, extension, mut meta) = WavJob {
        executable,
        model_folder: &model_folder,
        data_root,
        log_name: "diffrhythm2.log",
        backend: "cuda",
        timeout,
    }
    .run(params, cancel, progress, |output| {
        let mut arguments = job.arguments(&model_folder, output);
        if let Some((adapter, requested)) = &adapter {
            arguments.extend(crate::lora::python_arguments(
                Path::new(&settings.models_dir),
                adapter,
                requested,
            ));
        }
        arguments
    })
    .await?;
    meta["audio_origin"] = json!("mono");
    meta["effective_inference_steps"] = json!(job.steps);
    meta["cfg_scale"] = json!(job.cfg_strength);
    Ok((audio, extension, meta))
}

pub(crate) fn supports_lora(executable: &Path) -> bool {
    executable
        .parent()
        .and_then(|parent| std::fs::read(parent.join("DIFFRHYTHM2_RUNTIME.json")).ok())
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .is_some_and(|record| record["peft_lora"] == true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queued_description_and_style_reach_the_style_encoder_separately_from_lyrics() {
        use super::super::conditioning_tests::{each_profile, LYRICS, TEXT_CASES};
        each_profile("diffrhythm2", TEXT_CASES, |_, params, expected| {
            let args = Job::from_params(params)
                .unwrap()
                .arguments(Path::new("models"), Path::new("expected.wav"));
            assert_eq!(arg(&args, "--style"), expected);
            assert_eq!(arg(&args, "--lyrics"), LYRICS);
            assert_eq!(params["model_input"], expected);
        });
    }
    use serde_json::json;
    use std::path::Path;

    fn legacy_params() -> Value {
        json!({
            "style": "quiet piano",
            "lyrics": "[verse]\nHello city",
            "duration": 15.25,
            "seed": 7,
            "inference_steps": 0,
            "instrumental": false,
            "keep_caption": true,
            "variants": 1,
        })
    }

    fn arg<'a>(args: &'a [String], name: &str) -> &'a str {
        args.iter()
            .find_map(|arg| arg.strip_prefix(&format!("{name}=")))
            .unwrap_or_else(|| panic!("missing {name}"))
    }

    #[test]
    fn omitted_overrides_keep_the_pinned_sixteen_steps_and_cfg_two() {
        let job = Job::from_params(&legacy_params()).unwrap();
        assert_eq!(job.steps, 16);
        assert_eq!(job.cfg_strength, 2.0);
        let args = job.arguments(Path::new("models/diffrhythm2"), Path::new("song.wav"));
        assert_eq!(arg(&args, "--steps"), "16");
        assert_eq!(arg(&args, "--cfg-strength"), "2");
        assert_eq!(arg(&args, "--lyrics"), "[verse]\nHello city");
        assert_eq!(arg(&args, "--style"), "quiet piano");
        assert_eq!(arg(&args, "--duration"), "15.25");
        assert_eq!(arg(&args, "--seed"), "7");
    }

    #[test]
    fn non_default_steps_and_cfg_reach_the_python_cli() {
        let mut params = legacy_params();
        params["inference_steps"] = json!(32);
        params["cfg_scale"] = json!(3.5);
        let args = Job::from_params(&params)
            .unwrap()
            .arguments(Path::new("/models/diffrhythm2"), Path::new("/tmp/song.wav"));
        assert_eq!(arg(&args, "--steps"), "32");
        assert_eq!(arg(&args, "--cfg-strength"), "3.5");
        assert!(args
            .windows(2)
            .any(|pair| pair[0] == "--models" && pair[1] == "/models/diffrhythm2"));
        assert!(args
            .windows(2)
            .any(|pair| pair[0] == "--output" && pair[1] == "/tmp/song.wav"));
    }

    #[test]
    fn rejects_out_of_range_shared_inference_fields() {
        for (field, value) in [
            ("inference_steps", json!(201)),
            ("cfg_scale", json!(-0.1)),
            ("cfg_scale", json!(10.01)),
        ] {
            let mut params = legacy_params();
            params[field] = value;
            assert!(Job::from_params(&params).is_err());
        }
    }

    #[test]
    fn generate_request_without_cfg_keeps_legacy_zero_steps() {
        let snapshot: crate::types::GenerateRequest =
            serde_json::from_value(legacy_params()).unwrap();
        assert_eq!(snapshot.lyrics, "[verse]\nHello city");
        assert_eq!(snapshot.seed, 7);
        assert_eq!(snapshot.inference_steps, 0);
        assert!(snapshot.cfg_scale.is_none());
    }
}
