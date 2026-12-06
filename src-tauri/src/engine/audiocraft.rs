use super::{native::WavJob, progress::Progress};
use crate::{
    catalog::ProviderProfile,
    error::{message, Result},
    types::Settings,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{path::Path, time::Duration};
use tokio_util::sync::CancellationToken;

const MUSICGEN_SMALL: &str = "musicgen-small";

pub(crate) async fn generate(
    resources: &Path,
    data_root: &Path,
    settings: &Settings,
    profile: &ProviderProfile,
    params: &Value,
    cancel: &CancellationToken,
    progress: impl Fn(Progress),
) -> Result<(Vec<u8>, String, Value)> {
    let backend = &profile.platform(crate::hardware::inspect())?.backend;
    let executable = profile.runtime.executable(resources);
    let timeout = Duration::try_from_secs_f64(settings.timeout_minutes * 60.0)
        .map_err(|_| message("Invalid generation timeout"))?;
    let mut arguments = arguments(profile, &settings.models_dir, params)?;
    let models = Path::new(&settings.models_dir);
    if let Some((adapter, requested)) =
        crate::lora::saved(data_root, models, &profile.selection, params)?
    {
        require_musicgen_lora(&executable)?;
        arguments.extend(crate::lora::musicgen_arguments(
            models, &adapter, &requested,
        ));
    }
    WavJob {
        executable: &executable,
        model_folder: models,
        data_root,
        log_name: "audiocraft.log",
        backend,
        timeout,
    }
    .run(params, cancel, progress, |output| {
        arguments.extend(["--output".into(), output.to_string_lossy().into_owned()]);
        arguments
    })
    .await
}

pub(crate) fn require_musicgen_lora(executable: &Path) -> Result<()> {
    let metadata = std::fs::read(executable.with_file_name("audiocraft-runtime.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    if metadata.is_some_and(|metadata| metadata["musicgen_peft_lora"] == true) {
        return Ok(());
    }
    Err(message("lora_musicgen_update_runtime"))
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct MusicGenSampling {
    use_sampling: Option<bool>,
    top_k: Option<i64>,
    top_p: Option<f64>,
    temperature: Option<f64>,
    cfg_coef: Option<f64>,
    two_step_cfg: Option<bool>,
}

#[derive(Serialize)]
struct MusicGenParams {
    use_sampling: bool,
    top_k: i64,
    top_p: f64,
    temperature: f64,
    cfg_coef: f64,
    two_step_cfg: bool,
}

impl MusicGenParams {
    const DEFAULT: Self = Self {
        use_sampling: true,
        top_k: 250,
        top_p: 0.0,
        temperature: 1.0,
        cfg_coef: 3.0,
        two_step_cfg: false,
    };

    fn from_params(params: &Value) -> Result<Self> {
        let sampling = match params.get("musicgen") {
            None | Some(Value::Null) => MusicGenSampling::default(),
            Some(value) => serde_json::from_value(value.clone())
                .map_err(|_| message("Invalid MusicGen sampling"))?,
        };
        let resolved = Self {
            use_sampling: sampling.use_sampling.unwrap_or(Self::DEFAULT.use_sampling),
            top_k: sampling.top_k.unwrap_or(Self::DEFAULT.top_k),
            top_p: sampling.top_p.unwrap_or(Self::DEFAULT.top_p),
            temperature: sampling.temperature.unwrap_or(Self::DEFAULT.temperature),
            cfg_coef: sampling
                .cfg_coef
                .or_else(|| params["cfg_scale"].as_f64())
                .unwrap_or(Self::DEFAULT.cfg_coef),
            two_step_cfg: sampling.two_step_cfg.unwrap_or(Self::DEFAULT.two_step_cfg),
        };
        if !(0..=10_000).contains(&resolved.top_k)
            || !resolved.top_p.is_finite()
            || !(0.0..=1.0).contains(&resolved.top_p)
            || !resolved.temperature.is_finite()
            || !(0.0..=5.0).contains(&resolved.temperature)
            || !resolved.cfg_coef.is_finite()
            || !(0.0..=10.0).contains(&resolved.cfg_coef)
        {
            return Err(message("Invalid MusicGen sampling"));
        }
        Ok(resolved)
    }

    fn arguments(&self) -> [String; 12] {
        [
            "--use-sampling".into(),
            bool_flag(self.use_sampling),
            "--top-k".into(),
            self.top_k.to_string(),
            "--top-p".into(),
            self.top_p.to_string(),
            "--temperature".into(),
            self.temperature.to_string(),
            "--cfg-coef".into(),
            self.cfg_coef.to_string(),
            "--two-step-cfg".into(),
            bool_flag(self.two_step_cfg),
        ]
    }
}

pub(crate) fn validate_musicgen(params: &Value) -> Result<()> {
    MusicGenParams::from_params(params).map(|_| ())
}

pub(crate) fn persist_musicgen(params: &mut Value) -> Result<()> {
    params["musicgen"] = serde_json::to_value(MusicGenParams::from_params(params)?)?;
    Ok(())
}

fn bool_flag(value: bool) -> String {
    if value { "true" } else { "false" }.into()
}

fn arguments(profile: &ProviderProfile, models_dir: &str, params: &Value) -> Result<Vec<String>> {
    let capabilities = &profile.capabilities;
    let duration = params["duration"]
        .as_f64()
        .filter(|duration| {
            (f64::from(capabilities.min_duration)..=f64::from(capabilities.max_duration))
                .contains(duration)
        })
        .ok_or_else(|| message("Invalid AudioCraft duration"))?;
    let seed = params["seed"]
        .as_u64()
        .and_then(|seed| u32::try_from(seed).ok())
        .ok_or_else(|| message("Invalid AudioCraft seed"))?;
    let prompt = params["caption"]
        .as_str()
        .filter(|prompt| !prompt.trim().is_empty() && !prompt.contains('\0'))
        .ok_or_else(|| message("Invalid AudioCraft prompt"))?;
    let mut arguments = vec![
        "--profile".into(),
        profile.selection.synthesis.clone(),
        "--models-dir".into(),
        models_dir.into(),
        format!("--prompt={prompt}"),
        "--duration".into(),
        duration.to_string(),
        "--seed".into(),
        seed.to_string(),
    ];
    if profile.selection.synthesis == MUSICGEN_SMALL {
        arguments.extend(MusicGenParams::from_params(params)?.arguments());
    } else if params.get("musicgen").is_some_and(|value| !value.is_null()) {
        return Err(message("MAGNeT does not accept MusicGen sampling options"));
    } else if crate::magnet::matches(&profile.selection.synthesis) {
        arguments.extend(
            crate::magnet::Requested::from_params(params)
                .effective()
                .map_err(message)?
                .cli_flags(),
        );
    }
    Ok(arguments)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog;
    use serde_json::json;

    #[test]
    fn queued_description_and_style_reach_each_audiocraft_runner_in_one_argument() {
        use super::super::conditioning_tests::{each_profile, TEXT_CASES};
        each_profile("audiocraft", TEXT_CASES, |profile, params, expected| {
            let args = arguments(profile, "/models", params).unwrap();
            assert!(args.contains(&format!("--prompt={expected}")));
            assert_eq!(params["model_input"], expected);
        });
    }

    #[test]
    fn passes_the_profile_and_caption_as_arguments_without_shell_interpretation() {
        let catalog = catalog::catalog();
        let profile = catalog
            .profiles
            .iter()
            .find(|profile| profile.selection.synthesis == "musicgen-small")
            .unwrap();
        let prompt = "-Kölner Jazz; piano & drums\nsoft bass";
        let models = "/tmp/Modelle Müller";
        let params = json!({"caption": prompt, "duration": 2.5, "seed": u32::MAX});
        assert_eq!(
            profile
                .capabilities
                .cfg_range()
                .map(|range| (range.min, range.max, range.default)),
            Some((0.0, 10.0, 3.0))
        );
        assert_eq!(
            arguments(profile, models, &params).unwrap(),
            [
                "--profile",
                "musicgen-small",
                "--models-dir",
                models,
                &format!("--prompt={prompt}"),
                "--duration",
                "2.5",
                "--seed",
                "4294967295",
                "--use-sampling",
                "true",
                "--top-k",
                "250",
                "--top-p",
                "0",
                "--temperature",
                "1",
                "--cfg-coef",
                "3",
                "--two-step-cfg",
                "false",
            ]
        );
    }

    #[test]
    fn forwards_a_non_default_musicgen_cfg_coef_to_the_runner() {
        let catalog = catalog::catalog();
        let profile = catalog
            .profiles
            .iter()
            .find(|profile| profile.selection.synthesis == "musicgen-small")
            .unwrap();
        let params = json!({
            "caption": "brushed drums",
            "duration": 5.0,
            "seed": 42,
            "musicgen": { "cfg_coef": 4.5, "temperature": 0.8, "top_k": 50, "top_p": 0.9, "two_step_cfg": true }
        });
        assert_eq!(
            arguments(profile, "/models", &params).unwrap(),
            [
                "--profile",
                "musicgen-small",
                "--models-dir",
                "/models",
                "--prompt=brushed drums",
                "--duration",
                "5",
                "--seed",
                "42",
                "--use-sampling",
                "true",
                "--top-k",
                "50",
                "--top-p",
                "0.9",
                "--temperature",
                "0.8",
                "--cfg-coef",
                "4.5",
                "--two-step-cfg",
                "true",
            ]
        );
        let mut invalid = params.clone();
        invalid["musicgen"]["cfg_coef"] = json!(10.01);
        assert!(arguments(profile, "/models", &invalid).is_err());
        let shared =
            json!({"caption": "brushed drums", "duration": 5.0, "seed": 42, "cfg_scale": 4.5});
        assert!(arguments(profile, "/models", &shared)
            .unwrap()
            .windows(2)
            .any(|pair| pair == ["--cfg-coef", "4.5"]));
    }

    #[test]
    fn magnet_uses_the_exact_checkpoint_duration() {
        let catalog = catalog::catalog();
        let profile = catalog
            .profiles
            .iter()
            .find(|profile| profile.selection.synthesis == "magnet-small-30secs")
            .unwrap();
        for duration in [1, 10, 29, 31] {
            let params = json!({"caption": "jazz", "duration": duration, "seed": 0});
            assert!(arguments(profile, "/models", &params).is_err());
        }
        let params = json!({"caption": "jazz", "duration": 30, "seed": 0});
        let argv = arguments(profile, "/models", &params).unwrap();
        assert!(argv.windows(2).any(|pair| pair == ["--duration", "30"]));
        assert!(argv
            .windows(2)
            .any(|pair| pair == ["--decoding-steps", "20,10,10,10"]));
        let mut customized = params.clone();
        customized["magnet"] = json!({"temperature": 1.5, "decoding_steps": [60, 10, 10, 10]});
        let argv = arguments(profile, "/models", &customized).unwrap();
        assert!(argv.windows(2).any(|pair| pair == ["--temperature", "1.5"]));
        assert!(argv
            .windows(2)
            .any(|pair| pair == ["--decoding-steps", "60,10,10,10"]));
        let mut musicgen = params.clone();
        musicgen["musicgen"] = json!({ "cfg_coef": 4.5 });
        assert!(arguments(profile, "/models", &musicgen).is_err());
    }
}
