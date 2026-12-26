use super::{native::WavJob, progress::Progress};
use crate::{
    audio_facts,
    catalog::{self, GenerationCapabilities, ProviderProfile},
    error::{message, Result},
    generation_limits::{effective_cfg_scale, effective_configured_steps, MAX_INFERENCE_STEPS},
    labs::sound_effects,
    types::Settings,
};
use serde_json::{json, Value};
use std::{path::Path, time::Duration};
use tokio_util::sync::CancellationToken;

const DEFAULT_INFERENCE_STEPS: u32 = 8;
const DEFAULT_GUIDANCE_SCALE: f64 = 1.0;

struct RuntimeRequest {
    args: Vec<String>,
    steps: u32,
    guidance: f64,
}

impl RuntimeRequest {
    fn from_params(
        model: &Path,
        spec: &Path,
        backend: &str,
        capabilities: &GenerationCapabilities,
        sfx: bool,
        params: &Value,
    ) -> Result<Self> {
        let prompt = params["caption"]
            .as_str()
            .filter(|prompt| !prompt.trim().is_empty() && !prompt.contains('\0'))
            .ok_or_else(|| message("Stable Audio 3 requires a valid prompt"))?;
        let duration_range =
            f64::from(capabilities.min_duration)..=f64::from(capabilities.max_duration);
        let seconds = audio_facts::requested_duration(params)
            .filter(|seconds| duration_range.contains(seconds))
            .ok_or_else(|| message("Invalid Stable Audio 3 duration"))?;
        let seed = params["seed"]
            .as_u64()
            .ok_or_else(|| message("Missing Stable Audio 3 seed"))?;
        if capabilities
            .max_seed
            .is_some_and(|maximum| seed > u64::from(maximum))
        {
            return Err(message("Invalid Stable Audio 3 seed"));
        }
        if matches!(params.get("batch_size"), Some(value) if value.as_u64() != Some(1)) {
            return Err(message("Stable Audio 3 supports a batch size of 1"));
        }

        let steps = inference_steps(params, capabilities)?;
        let guidance = guidance_scale(params, capabilities)?;
        let text = crate::model_conditioning::saved(params)
            .map(str::to_owned)
            .unwrap_or_else(|| crate::model_conditioning::stable_audio_text(prompt, sfx));
        let audio = optional_path(params, "audio_input")?;
        let audio_kind = optional_enum(
            params,
            "audio_input_kind",
            &["init_audio", "inpaint_audio"],
            "Invalid Stable Audio 3 audio input kind",
        )?;
        let inpaint_start = optional_text(params, "inpaint_mask_start_sec")?;
        let inpaint_end = optional_text(params, "inpaint_mask_end_sec")?;
        if audio.is_none()
            && (audio_kind.is_some() || inpaint_start.is_some() || inpaint_end.is_some())
        {
            return Err(message("Stable Audio 3 audio edits require an audio input"));
        }
        if audio_kind == Some("inpaint_audio") && (inpaint_start.is_none() || inpaint_end.is_none())
        {
            return Err(message(
                "Stable Audio 3 inpainting requires start and end times",
            ));
        }
        if audio_kind != Some("inpaint_audio") && (inpaint_start.is_some() || inpaint_end.is_some())
        {
            return Err(message(
                "Stable Audio 3 inpaint masks require audio_input_kind=inpaint_audio",
            ));
        }
        let noise = optional_finite(params, "init_noise_level")?;
        if let Some(level) = noise {
            if !(0.0..=1.0).contains(&level) {
                return Err(message("Invalid Stable Audio 3 init noise level"));
            }
            if audio.is_none() {
                return Err(message("Stable Audio 3 init noise requires an audio input"));
            }
        }

        let mut args = vec![
            "--task".into(),
            "gen".into(),
            "--family".into(),
            "stable_audio".into(),
            "--backend".into(),
            backend.into(),
            "--model".into(),
            model.to_string_lossy().into(),
            "--model-spec-override".into(),
            spec.to_string_lossy().into(),
            "--text".into(),
            text,
        ];
        if let Some(audio) = audio {
            args.extend(["--audio".into(), audio.into()]);
        }
        let rendered = if sfx {
            sound_effects::rendered_seconds(seconds)
        } else {
            seconds
        };
        push_option(&mut args, "duration_sec", rendered);
        push_option(&mut args, "num_inference_steps", steps);
        push_option(&mut args, "guidance_scale", guidance);
        let options = params.get("stable_audio").unwrap_or(params);
        if let Some(apg) = optional_finite(options, "apg_scale")? {
            push_option(&mut args, "apg_scale", apg);
        }
        if let Some(sampler) = optional_enum(
            options,
            "sampler_mode",
            &["pingpong", "euler"],
            "Invalid Stable Audio 3 sampler",
        )? {
            push_option(&mut args, "sampler_mode", sampler);
        }
        if guidance as f32 != 1.0 {
            if let Some(negative) =
                crate::inference_options::negative_prompt(options["negative_prompt"].as_str())?
            {
                push_option(&mut args, "negative_prompt", negative.replace('|', ","));
            }
        }
        if let Some(padding) = optional_finite(params, "duration_padding_sec")? {
            if padding < 0.0 {
                return Err(message("Invalid Stable Audio 3 duration padding"));
            }
            push_option(&mut args, "duration_padding_sec", padding);
        }
        if let Some(truncate) = optional_bool(params, "truncate_output_to_duration")? {
            push_option(&mut args, "truncate_output_to_duration", truncate);
        }
        if let Some(chunked) = optional_bool(params, "chunked_decode")? {
            push_option(&mut args, "chunked_decode", chunked);
        }
        if let Some(noise) = noise {
            push_option(&mut args, "init_noise_level", noise);
        }
        if let Some(kind) = audio_kind {
            push_option(&mut args, "audio_input_kind", kind);
        }
        if let Some(start) = inpaint_start {
            push_option(&mut args, "inpaint_mask_start_sec", start);
        }
        if let Some(end) = inpaint_end {
            push_option(&mut args, "inpaint_mask_end_sec", end);
        }
        args.extend([
            "--session-option".into(),
            "stable_audio.mem_saver=true".into(),
            "--seed".into(),
            seed.to_string(),
        ]);
        Ok(Self {
            args,
            steps,
            guidance,
        })
    }

    fn arguments(&self, output: &Path) -> Vec<String> {
        let mut args = self.args.clone();
        args.extend(["--out".into(), output.to_string_lossy().into()]);
        args
    }
}

#[cfg(test)]
fn arguments(
    model: &Path,
    spec: &Path,
    backend: &str,
    capabilities: &GenerationCapabilities,
    sfx: bool,
    params: &Value,
) -> Result<Vec<String>> {
    Ok(RuntimeRequest::from_params(model, spec, backend, capabilities, sfx, params)?.args)
}

fn inference_steps(params: &Value, capabilities: &GenerationCapabilities) -> Result<u32> {
    let requested = integer_field(params, &["inference_steps", "num_inference_steps"])?;
    if let Some(range) = capabilities.step_range() {
        if let Some(steps) = requested {
            if !(range.min..=range.max).contains(&steps) {
                return Err(message("Invalid Stable Audio 3 inference steps"));
            }
            return Ok(steps);
        }
        return Ok(effective_configured_steps(0, range));
    }
    let steps = requested.unwrap_or(DEFAULT_INFERENCE_STEPS);
    if !(1..=MAX_INFERENCE_STEPS).contains(&steps) {
        return Err(message("Invalid Stable Audio 3 inference steps"));
    }
    Ok(steps)
}

fn guidance_scale(params: &Value, capabilities: &GenerationCapabilities) -> Result<f64> {
    let requested = first_finite(params, &["cfg_scale", "guidance_scale"])?;
    if let Some(range) = capabilities.cfg_range() {
        if let Some(guidance) = requested {
            if guidance < range.min || guidance > range.max {
                return Err(message("Invalid Stable Audio 3 guidance"));
            }
            return Ok(guidance);
        }
        return Ok(effective_cfg_scale(None, range));
    }
    let guidance = requested.unwrap_or(DEFAULT_GUIDANCE_SCALE);
    if !guidance.is_finite() || guidance < 0.0 {
        return Err(message("Invalid Stable Audio 3 guidance"));
    }
    Ok(guidance)
}

fn push_option(args: &mut Vec<String>, name: &str, value: impl std::fmt::Display) {
    args.push("--request-option".into());
    args.push(format!("{name}={value}"));
}

fn integer_field(params: &Value, keys: &[&str]) -> Result<Option<u32>> {
    for key in keys {
        match params.get(*key) {
            None | Some(Value::Null) => continue,
            Some(value) => {
                let Some(number) = as_u32(value) else {
                    return Err(message(format!("Invalid Stable Audio 3 {key}")));
                };
                if number > 0 {
                    return Ok(Some(number));
                }
            }
        }
    }
    Ok(None)
}

fn first_finite(params: &Value, keys: &[&str]) -> Result<Option<f64>> {
    for key in keys {
        if let Some(value) = optional_finite(params, key)? {
            return Ok(Some(value));
        }
    }
    Ok(None)
}

fn as_u32(value: &Value) -> Option<u32> {
    value
        .as_u64()
        .and_then(|number| u32::try_from(number).ok())
        .or_else(|| {
            let number = value.as_f64()?;
            if number.is_finite()
                && number >= 0.0
                && number.fract() == 0.0
                && number <= f64::from(u32::MAX)
            {
                Some(number as u32)
            } else {
                None
            }
        })
}

fn optional_finite(params: &Value, key: &str) -> Result<Option<f64>> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_f64()
            .filter(|number| number.is_finite())
            .map(Some)
            .ok_or_else(|| message(format!("Invalid Stable Audio 3 {key}"))),
    }
}

fn optional_bool(params: &Value, key: &str) -> Result<Option<bool>> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_bool()
            .map(Some)
            .ok_or_else(|| message(format!("Invalid Stable Audio 3 {key}"))),
    }
}

fn optional_text<'a>(params: &'a Value, key: &str) -> Result<Option<&'a str>> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => value
            .as_str()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .ok_or_else(|| message(format!("Invalid Stable Audio 3 {key}")))
            .and_then(|text| {
                if text.contains('\0') {
                    Err(message(format!("Invalid Stable Audio 3 {key}")))
                } else {
                    Ok(Some(text))
                }
            }),
    }
}

fn optional_path<'a>(params: &'a Value, key: &str) -> Result<Option<&'a str>> {
    optional_text(params, key)
}

fn optional_enum<'a>(
    params: &'a Value,
    key: &str,
    allowed: &[&str],
    error: &str,
) -> Result<Option<&'a str>> {
    match optional_text(params, key)? {
        None => Ok(None),
        Some(value) if allowed.contains(&value) => Ok(Some(value)),
        Some(_) => Err(message(error)),
    }
}

fn verify_output(audio: &[u8], duration: Option<f64>, max_duration: u32) -> Result<()> {
    // WavJob validates PCM before this check. The audio.cpp launcher writes fmt first.
    if audio.get(12..16) != Some(b"fmt ") || audio.get(22..24) != Some(&[2, 0]) {
        return Err(message("Stable Audio 3 did not return stereo WAV audio"));
    }
    if !duration.is_some_and(|seconds| seconds <= f64::from(max_duration)) {
        return Err(message(
            "Stable Audio 3 exceeded its maximum output duration",
        ));
    }
    Ok(())
}

/// Replace a sound that was rendered longer than requested by its beginning.
fn cut_short_sound(audio: &mut Vec<u8>, params: &Value, meta: &mut Value) -> Result<()> {
    let Some(seconds) = audio_facts::requested_duration(params)
        .filter(|&seconds| sound_effects::rendered_seconds(seconds) > seconds)
    else {
        return Ok(());
    };
    *audio = sound_effects::cut(audio, seconds)?;
    audio_facts::record_duration(audio_facts::duration(audio)?, params, meta);
    Ok(())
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
    let platform = profile.platform(crate::hardware::inspect())?;
    let executable = profile.runtime.executable(resources);
    let model_folder = Path::new(&settings.models_dir);
    let checkpoint = catalog::required(&profile.selection)?
        .into_iter()
        .find(|asset| {
            asset.role == "weights"
                && asset.source.as_ref().is_some_and(|source| {
                    source.path == "model.safetensors" || source.path.ends_with(".gguf")
                })
        })
        .ok_or_else(|| message("Missing Stable Audio 3 checkpoint pin"))?;
    // Pass the verified checkpoint itself so neighboring files cannot change which format is loaded.
    let model = model_folder.join(checkpoint.file);
    let adapted =
        crate::lora::gguf_model(data_root, model_folder, &profile.selection, params, cancel)
            .await?;
    let spec = executable
        .parent()
        .ok_or_else(|| message("Invalid Stable Audio 3 runtime location"))?
        .join("model_specs/stable_audio.json");
    let job = WavJob {
        executable: &executable,
        model_folder,
        data_root,
        log_name: "stable-audio-3.log",
        backend: &platform.backend,
        timeout: Duration::from_secs_f64(settings.timeout_minutes * 60.0),
    };
    let sfx = checkpoint.family == "stable-audio-3-small-sfx";
    let capabilities =
        sound_effects::engine_capabilities(&profile.selection, &profile.capabilities);
    let request = RuntimeRequest::from_params(
        adapted
            .as_ref()
            .map_or(model.as_path(), |(_, file)| file.as_path()),
        &spec,
        &platform.backend,
        &capabilities,
        sfx,
        params,
    )?;
    let (mut audio, format, mut meta) = job
        .run(params, cancel, progress, |output| request.arguments(output))
        .await?;
    verify_output(&audio, meta["duration"].as_f64(), capabilities.max_duration)?;
    if sfx {
        cut_short_sound(&mut audio, params, &mut meta)?;
    }
    meta["generation_profile"] = params["generation_profile"].clone();
    meta["inference_steps"] = json!(request.steps);
    meta["effective_inference_steps"] = json!(request.steps);
    meta["cfg_scale"] = json!(request.guidance);
    meta["guidance_scale"] = json!(request.guidance);
    Ok((audio, format, meta))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{FloatRange, InferenceControls, IntegerRange, Selection};
    use serde_json::json;

    #[test]
    fn queued_description_and_style_reach_all_music_and_sfx_checkpoints() {
        use super::super::conditioning_tests::{each_profile, option, TEXT_CASES};
        each_profile("stable-audio-3", TEXT_CASES, |profile, params, text| {
            let sfx = profile.selection.synthesis.contains("-sfx-");
            let model = Path::new("model.gguf");
            let spec = Path::new("spec.json");
            let output = Path::new("song.wav");
            let args = RuntimeRequest::from_params(
                model,
                spec,
                "metal",
                &profile.capabilities,
                sfx,
                params,
            )
            .unwrap()
            .arguments(output);
            let expected = if sfx {
                text.to_owned()
            } else {
                format!("TrackType: Music, VocalType: Instrumental, {text}")
            };
            assert_eq!(option(&args, "--text"), expected);
            assert_eq!(params["model_input"], expected);
        });
    }

    fn capabilities(max_duration: u32) -> GenerationCapabilities {
        GenerationCapabilities {
            min_duration: 5,
            max_duration,
            max_variants: 1,
            prompt: true,
            style_description: false,
            lyrics: false,
            lyrics_required: false,
            instrumental: true,
            instrumental_experimental: false,
            bpm: false,
            advanced: false,
            analysis: false,
            reference_audio: false,
            yue2_options: false,
            flash_options: false,
            flash_service: false,
            sound_effects: false,
            max_seed: Some(2_147_483_647),
            output_kind: crate::types::OutputKind::Audio,
            bars: None,
            inference: Some(InferenceControls {
                steps: Some(IntegerRange {
                    min: 1,
                    max: MAX_INFERENCE_STEPS,
                    default: DEFAULT_INFERENCE_STEPS,
                }),
                cfg_scale: Some(FloatRange {
                    min: 0.0,
                    max: 20.0,
                    default: DEFAULT_GUIDANCE_SCALE,
                    step: Some(0.1),
                }),
            }),
        }
    }

    fn command(max_duration: u32, params: &Value) -> Result<Vec<String>> {
        arguments(
            Path::new("Model Files/model.safetensors"),
            Path::new("model_specs/stable_audio.json"),
            "metal",
            &capabilities(max_duration),
            false,
            params,
        )
    }

    fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
        let prefix = format!("{name}=");
        args.windows(2).find_map(|pair| {
            (pair[0] == "--request-option")
                .then_some(())
                .and_then(|_| pair[1].strip_prefix(&prefix))
        })
    }

    #[test]
    fn the_sfx_route_uses_the_pinned_gguf_and_keeps_its_prompt() {
        let args = arguments(
            Path::new("stable-audio-3-small-sfx/stable-audio-3-small-sfx-q8_0.gguf"),
            Path::new("model_specs/stable_audio.json"),
            "metal",
            &capabilities(10),
            true,
            &serde_json::json!({"caption": "oncoming train", "duration": 7, "seed": 2}),
        )
        .unwrap();
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--text", "oncoming train"]));
        assert!(args.windows(2).any(|pair| pair
            == [
                "--model",
                "stable-audio-3-small-sfx/stable-audio-3-small-sfx-q8_0.gguf"
            ]));
        assert_eq!(option(&args, "num_inference_steps"), Some("8"));
        assert_eq!(option(&args, "guidance_scale"), Some("1"));
    }

    #[test]
    fn a_very_short_sound_is_rendered_longer_and_saved_as_requested() {
        let sound = GenerationCapabilities {
            min_duration: 1,
            ..capabilities(60)
        };
        for (seconds, rendered) in [(1, "2"), (4, "5"), (5, "5"), (60, "60")] {
            let params = json!({"caption": "footsteps", "duration": seconds, "seed": 2});
            let render = |sfx| {
                arguments(
                    Path::new("model.gguf"),
                    Path::new("spec.json"),
                    "metal",
                    &sound,
                    sfx,
                    &params,
                )
                .unwrap()
            };
            assert_eq!(option(&render(true), "duration_sec"), Some(rendered));
            let unchanged = seconds.to_string();
            assert_eq!(option(&render(false), "duration_sec"), Some(&*unchanged));

            let frames = rendered.parse::<u32>().unwrap() * 1000;
            let mut audio = sound_effects::tests::stereo(frames, 1000);
            let mut meta = json!({});
            audio_facts::record_duration(f64::from(frames) / 1000.0, &params, &mut meta);
            cut_short_sound(&mut audio, &params, &mut meta).unwrap();
            assert_eq!(audio_facts::duration(&audio).unwrap(), f64::from(seconds));
            assert_eq!(meta["duration"], f64::from(seconds));
            assert!(meta.get("duration_warning").is_none());
        }
    }

    #[test]
    fn passes_the_verified_checkpoint_and_single_instrumental_prompt() {
        let params = json!({
            "caption": "--drums | café piano",
            "duration": 12.5,
            "seed": 42,
            "lyrics": "[Instrumental]",
        });
        assert_eq!(
            command(120, &params).unwrap(),
            [
                "--task",
                "gen",
                "--family",
                "stable_audio",
                "--backend",
                "metal",
                "--model",
                "Model Files/model.safetensors",
                "--model-spec-override",
                "model_specs/stable_audio.json",
                "--text",
                "TrackType: Music, VocalType: Instrumental, --drums , café piano",
                "--request-option",
                "duration_sec=12.5",
                "--request-option",
                "num_inference_steps=8",
                "--request-option",
                "guidance_scale=1",
                "--session-option",
                "stable_audio.mem_saver=true",
                "--seed",
                "42",
            ]
        );
    }

    #[test]
    fn forwards_non_default_steps_and_guidance_to_the_runner() {
        let params = json!({
            "caption": "warm analog pad",
            "duration": 24,
            "seed": 7,
            "inference_steps": 16,
            "cfg_scale": 2.5,
        });
        let args = command(120, &params).unwrap();
        assert_eq!(option(&args, "duration_sec"), Some("24"));
        assert_eq!(option(&args, "num_inference_steps"), Some("16"));
        assert_eq!(option(&args, "guidance_scale"), Some("2.5"));
        assert!(args.windows(2).any(|pair| pair == ["--seed", "7"]));
    }

    #[test]
    fn omitted_or_zero_steps_keep_the_runner_default() {
        let mut params =
            json!({"caption": "ambient", "duration": 12, "seed": 1, "inference_steps": 0});
        let args = command(120, &params).unwrap();
        assert_eq!(option(&args, "num_inference_steps"), Some("8"));
        assert_eq!(option(&args, "guidance_scale"), Some("1"));
        params["inference_steps"] = json!(201);
        assert!(command(120, &params).is_err());
        params["inference_steps"] = json!(8);
        params["cfg_scale"] = json!(-0.1);
        assert!(command(120, &params).is_err());
    }

    #[test]
    fn every_small_music_precision_forwards_the_same_sampling_options() {
        let params = json!({
            "caption": "small music",
            "duration": 11,
            "seed": 3,
            "num_inference_steps": 12,
            "guidance_scale": 1.5,
            "sampler_mode": "euler",
            "apg_scale": 0.8,
            "negative_prompt": "noise | hiss",
        });
        for model in [
            "stable-audio-3-small-music/model.safetensors",
            "stable-audio-3-small-music/stable-audio-3-small-music-q8_0.gguf",
            "stable-audio-3-small-music/stable-audio-3-small-music-f16.gguf",
        ] {
            let args = arguments(
                Path::new(model),
                Path::new("model_specs/stable_audio.json"),
                "metal",
                &capabilities(120),
                false,
                &params,
            )
            .unwrap();
            assert!(args.windows(2).any(|pair| pair == ["--model", model]));
            assert_eq!(option(&args, "num_inference_steps"), Some("12"));
            assert_eq!(option(&args, "guidance_scale"), Some("1.5"));
            assert_eq!(option(&args, "sampler_mode"), Some("euler"));
            assert_eq!(option(&args, "apg_scale"), Some("0.8"));
            assert_eq!(option(&args, "negative_prompt"), Some("noise , hiss"));
            assert!(args.windows(2).any(|pair| pair
                == [
                    "--text",
                    "TrackType: Music, VocalType: Instrumental, small music"
                ]));
        }
    }

    #[test]
    fn skips_negative_conditioning_when_cfg_is_off_or_text_is_blank() {
        let mut params = json!({"caption": "jazz", "duration": 11, "seed": 3,
            "cfg_scale": 1, "stable_audio": {"negative_prompt": "noise"}});
        let args = command(120, &params).unwrap();
        assert_eq!(option(&args, "negative_prompt"), None);

        params["cfg_scale"] = json!(2);
        params["stable_audio"]["negative_prompt"] = json!("  ");
        let args = command(120, &params).unwrap();
        assert_eq!(option(&args, "negative_prompt"), None);
    }

    #[test]
    fn forwards_init_audio_and_inpaint_options() {
        let mut params = json!({
            "caption": "extend the piano",
            "duration": 20,
            "seed": 4,
            "audio_input": "reference clip.wav",
            "audio_input_kind": "init_audio",
            "init_noise_level": 0.35,
        });
        let args = command(120, &params).unwrap();
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--audio", "reference clip.wav"]));
        assert_eq!(option(&args, "audio_input_kind"), Some("init_audio"));
        assert_eq!(option(&args, "init_noise_level"), Some("0.35"));

        params["audio_input_kind"] = json!("inpaint_audio");
        params["inpaint_mask_start_sec"] = json!("1.5");
        params["inpaint_mask_end_sec"] = json!("4");
        let inpaint = command(120, &params).unwrap();
        assert_eq!(option(&inpaint, "audio_input_kind"), Some("inpaint_audio"));
        assert_eq!(option(&inpaint, "inpaint_mask_start_sec"), Some("1.5"));
        assert_eq!(option(&inpaint, "inpaint_mask_end_sec"), Some("4"));

        params.as_object_mut().unwrap().remove("audio_input");
        assert!(command(120, &params).is_err());
    }

    #[test]
    fn small_music_profiles_share_runtime_pins_and_duration() {
        let catalog = catalog::catalog();
        for synthesis in [
            "stable-audio-3-small-music",
            "stable-audio-3-small-music-q8_0",
            "stable-audio-3-small-music-f16",
        ] {
            let profile = catalog
                .profile(&Selection {
                    provider: "stable-audio-3".into(),
                    synthesis: synthesis.into(),
                    language: String::new(),
                })
                .unwrap();
            assert_eq!(profile.capabilities.min_duration, 5);
            assert_eq!(profile.capabilities.max_duration, 120);
            assert_eq!(profile.capabilities.max_seed, Some(2_147_483_647));
            assert_eq!(profile.capabilities.max_variants, 1);
            assert!(profile.capabilities.prompt && profile.capabilities.instrumental);
            assert!(!profile.capabilities.lyrics && !profile.capabilities.advanced);
            assert!(!profile.capabilities.reference_audio);
            assert_eq!(
                profile.runtime.revision,
                "b913f2e4cfc731eb97712af5545d80f3dbd68cad"
            );
            assert_eq!(
                profile.runtime.executable,
                "engine/providers/audio.cpp/audiocpp_cli"
            );
        }
    }

    #[test]
    fn enforces_each_profile_duration_and_resolved_seed() {
        for max_duration in [120, 380] {
            let mut params = json!({"caption": "ambient", "duration": max_duration, "seed": 0});
            assert!(command(max_duration, &params).is_ok());
            params["duration"] = json!(f64::from(max_duration) + 0.01);
            assert!(command(max_duration, &params).is_err());
            params["duration"] = json!(4.99);
            assert!(command(max_duration, &params).is_err());
            params["duration"] = json!(5);
            assert!(command(max_duration, &params).is_ok());
            params["seed"] = json!(-1);
            assert!(command(max_duration, &params).is_err());
            params["seed"] = json!(0);
            params["caption"] = json!("invalid\0prompt");
            assert!(command(max_duration, &params).is_err());
        }
    }

    fn silent_wav(channels: u16, seconds: u32) -> Vec<u8> {
        let rate = 1000u32;
        let frame_bytes = channels * 2;
        let byte_rate = rate * u32::from(frame_bytes);
        let data_bytes = seconds * byte_rate;
        let mut wav = Vec::new();
        wav.extend(b"RIFF");
        wav.extend((data_bytes + 36).to_le_bytes());
        wav.extend(b"WAVEfmt ");
        wav.extend(16u32.to_le_bytes());
        wav.extend(1u16.to_le_bytes());
        wav.extend(channels.to_le_bytes());
        wav.extend(rate.to_le_bytes());
        wav.extend(byte_rate.to_le_bytes());
        wav.extend(frame_bytes.to_le_bytes());
        wav.extend(16u16.to_le_bytes());
        wav.extend(b"data");
        wav.extend(data_bytes.to_le_bytes());
        wav.resize(44 + data_bytes as usize, 0);
        wav
    }

    #[test]
    fn expects_stereo_and_checks_the_measured_duration() {
        let measured = |audio: &[u8]| Some(crate::audio_facts::duration(audio).unwrap());
        for max_duration in [120, 380] {
            let stereo = silent_wav(2, max_duration);
            assert!(verify_output(&stereo, measured(&stereo), max_duration).is_ok());
            let mono = silent_wav(1, max_duration);
            assert!(verify_output(&mono, measured(&mono), max_duration).is_err());
            let long = silent_wav(2, max_duration + 1);
            assert!(verify_output(&long, measured(&long), max_duration).is_err());
        }
    }
}
