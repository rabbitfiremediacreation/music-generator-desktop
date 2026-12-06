use super::{native::WavJob, progress::Progress};
use crate::{
    audio_facts,
    catalog::ProviderProfile,
    error::{message, Result},
    generation_limits::{
        effective_cfg_scale, effective_configured_steps, validate_effective_request,
    },
    types::{GenerateRequest, Settings},
};
use serde_json::{json, Value};
use std::{path::Path, time::Duration};
use tokio_util::sync::CancellationToken;

const SAMPLE_RATE: u32 = 48_000;

struct Clip<'a> {
    description: &'a str,
    negative_prompt: Option<&'a str>,
    bars: u32,
    bpm: u32,
    seed: u32,
    steps: u32,
    cfg_scale: f64,
    device: &'static str,
}

impl<'a> Clip<'a> {
    fn from_params(profile: &ProviderProfile, params: &'a Value, backend: &str) -> Result<Self> {
        let request: GenerateRequest = serde_json::from_value(params.clone())?;
        let description = crate::model_conditioning::saved(params)
            .or_else(|| params["caption"].as_str())
            .unwrap_or_default()
            .trim();
        let capabilities = &profile.capabilities;
        validate_effective_request(&request, capabilities, description)?;
        let cfg_scale = capabilities
            .cfg_range()
            .map(|range| effective_cfg_scale(request.cfg_scale, range))
            .unwrap_or(6.0);
        let negative_prompt = crate::inference_options::negative_prompt(
            params["mimetic"]["negative_prompt"].as_str(),
        )?;
        Ok(Self {
            description,
            negative_prompt: negative_prompt.filter(|_| cfg_scale > 1.0),
            bars: request.bars.ok_or_else(|| message("Missing bar count"))?,
            bpm: request.bpm,
            seed: u32::try_from(request.seed)
                .map_err(|_| message("Invalid saved Mimetic A0 seed"))?,
            steps: capabilities
                .step_range()
                .map(|range| effective_configured_steps(request.inference_steps, range))
                .unwrap_or(50),
            cfg_scale,
            device: match backend {
                "metal" => "mps",
                "cpu" => "cpu",
                "cuda" => "cuda",
                _ => return Err(message("Unknown Mimetic A0 backend")),
            },
        })
    }

    fn arguments(&self, models: &Path, output: &Path) -> Vec<String> {
        let mut args = vec![
            "--model-folder".into(),
            models.to_string_lossy().into_owned(),
            "--output".into(),
            output.to_string_lossy().into_owned(),
            format!("--prompt={}", self.description),
            "--bars".into(),
            self.bars.to_string(),
            "--bpm".into(),
            self.bpm.to_string(),
            "--seed".into(),
            self.seed.to_string(),
            "--steps".into(),
            self.steps.to_string(),
            "--cfg-scale".into(),
            self.cfg_scale.to_string(),
            "--device".into(),
            self.device.into(),
        ];
        if let Some(prompt) = self.negative_prompt {
            args.push(format!("--negative-prompt={prompt}"));
        }
        args
    }

    fn check_output(&self, wav: &[u8]) -> Result<()> {
        let format = audio_facts::wav_facts(wav)?;
        let frames = u64::from(self.bars) * 240 * u64::from(SAMPLE_RATE) / u64::from(self.bpm);
        if format.sample_rate_hz != SAMPLE_RATE
            || format.channels != 2
            || format.bits_per_sample != 24
            || format.frames != frames
        {
            return Err(message(format!(
                "Mimetic A0 must return {frames} frames of 48 kHz stereo PCM24 WAV"
            )));
        }
        Ok(())
    }
}

pub(crate) async fn generate(
    resources: &Path,
    data_root: &Path,
    settings: &Settings,
    profile: &ProviderProfile,
    params: &Value,
    cancel: &CancellationToken,
    progress: impl Fn(Progress),
) -> Result<(Vec<u8>, String, Value)> {
    let backend = profile
        .platform(crate::hardware::inspect())?
        .backend
        .as_str();
    let clip = Clip::from_params(profile, params, backend)?;
    let executable = profile.runtime.executable(resources);
    let job = WavJob {
        executable: &executable,
        model_folder: Path::new(&settings.models_dir),
        data_root,
        log_name: "mimetic-a0.log",
        backend,
        timeout: Duration::try_from_secs_f64(settings.timeout_minutes * 60.0)
            .map_err(|_| message("Invalid generation timeout"))?,
    };
    let (wav, extension, mut meta) = job
        .run(params, cancel, progress, |path| {
            clip.arguments(job.model_folder, path)
        })
        .await?;
    clip.check_output(&wav)?;
    meta["bars"] = json!(clip.bars);
    meta["bpm"] = json!(clip.bpm);
    meta["timesignature"] = json!("4/4");
    meta["inference_steps"] = json!(clip.steps);
    meta["effective_inference_steps"] = json!(clip.steps);
    meta["cfg_scale"] = json!(clip.cfg_scale);
    Ok((wav, extension, meta))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queued_description_and_style_reach_the_clip_runner_in_one_argument() {
        use super::super::conditioning_tests::{each_profile, TEXT_CASES};
        each_profile("mimetic-a0", TEXT_CASES, |profile, params, expected| {
            let clip = Clip::from_params(profile, params, "metal").unwrap();
            assert!(clip
                .arguments(Path::new("models"), Path::new("clip.wav"))
                .contains(&format!("--prompt={expected}")));
            assert_eq!(params["model_input"], expected);
        });
    }

    fn wav(rate: u32, channels: u16, bits: u16, frames: u32) -> Vec<u8> {
        let align = channels * bits / 8;
        let data = frames * u32::from(align);
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&channels.to_le_bytes());
        wav.extend_from_slice(&rate.to_le_bytes());
        wav.extend_from_slice(&(rate * u32::from(align)).to_le_bytes());
        wav.extend_from_slice(&align.to_le_bytes());
        wav.extend_from_slice(&bits.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&data.to_le_bytes());
        wav.resize(44 + data as usize, 0);
        wav
    }

    #[test]
    fn runner_receives_meter_seed_paths_and_description_as_arguments() {
        let clip = Clip {
            description: "--bpm=33, offene Hi-Hat",
            negative_prompt: None,
            bars: 1,
            bpm: 124,
            seed: u32::MAX,
            steps: 50,
            cfg_scale: 6.0,
            device: "mps",
        };
        assert_eq!(
            clip.arguments(Path::new("/models Musík"), Path::new("/work dir/song.wav")),
            [
                "--model-folder",
                "/models Musík",
                "--output",
                "/work dir/song.wav",
                "--prompt=--bpm=33, offene Hi-Hat",
                "--bars",
                "1",
                "--bpm",
                "124",
                "--seed",
                "4294967295",
                "--steps",
                "50",
                "--cfg-scale",
                "6",
                "--device",
                "mps",
            ]
        );
    }

    #[test]
    fn runner_receives_non_default_steps_and_cfg_scale() {
        let clip = Clip {
            description: "house drums",
            negative_prompt: None,
            bars: 2,
            bpm: 100,
            seed: 17,
            steps: 32,
            cfg_scale: 4.5,
            device: "cpu",
        };
        let arguments = clip.arguments(Path::new("/models"), Path::new("/out.wav"));
        assert_eq!(
            arguments[arguments.iter().position(|flag| flag == "--steps").unwrap() + 1],
            "32"
        );
        assert_eq!(
            arguments[arguments
                .iter()
                .position(|flag| flag == "--cfg-scale")
                .unwrap()
                + 1],
            "4.5"
        );
        assert_eq!(
            arguments[arguments
                .iter()
                .position(|flag| flag == "--device")
                .unwrap()
                + 1],
            "cpu"
        );
    }

    #[test]
    fn crop_has_exact_frames_and_requires_stereo_48khz_pcm24() {
        let clip = Clip {
            description: "house drums",
            negative_prompt: None,
            bars: 1,
            bpm: 124,
            seed: 31,
            steps: 50,
            cfg_scale: 6.0,
            device: "mps",
        };
        let frames = 92_903;
        assert!(clip.check_output(&wav(48_000, 2, 24, frames)).is_ok());
        for invalid in [
            wav(48_000, 2, 24, frames + 1),
            wav(48_000, 1, 24, frames),
            wav(48_000, 2, 16, frames),
            wav(44_100, 2, 24, frames),
        ] {
            assert!(clip.check_output(&invalid).is_err());
        }
    }
}

#[cfg(all(test, target_os = "macos", target_arch = "aarch64"))]
mod acceptance;
