//! MuLaCover request mapping for the pinned audio.cpp v0.9.5 runner.
//!
//! Sampling and remix fields live under `params.mulacover`. Missing fields restore
//! the audio.cpp request defaults the previous adapter left implicit. Q8_0 and F16
//! share this contract. Desktop jobs use reference-audio conditioning; MIDI is a
//! mutually exclusive runner mode.
use crate::error::{message, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

pub const PINNED_RUNTIME_REVISION: &str = "61c7838baf1f7f34769b5b7bd369c0d78edf9535";
pub const Q8_0: &str = "mulacover-noncommercial";
pub const F16: &str = "mulacover-noncommercial-f16";
pub const Q8_0_FILE: &str = "mulacover/MuLaCover-Q8_0.gguf";
pub const F16_FILE: &str = "mulacover/MuLaCover-F16.gguf";

pub const DEFAULT_TEMPERATURE: f64 = 1.0;
pub const DEFAULT_TOP_K: u32 = 250;
pub const DEFAULT_GUIDANCE_SCALE: f64 = 1.5;
pub const DEFAULT_NUM_INFERENCE_STEPS: u32 = 10;
pub const DEFAULT_CODEC_GUIDANCE_SCALE: f64 = 1.25;
pub const RUNNER_DEFAULT_DURATION_SEC: f64 = 300.0;
pub const LAUNCHER_THREADS: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReferenceMode {
    Audio,
    Midi,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct MulacoverOptions {
    /// Stored by `persist_effective_params`; mode is always derived from MIDI vs WAV.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reference_mode: Option<ReferenceMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guidance_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_inference_steps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub codec_guidance_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bpm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub melody_file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chord_file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drum_file: Option<String>,
}

impl MulacoverOptions {
    pub fn validate(&self, has_reference_audio: bool) -> Result<()> {
        let params = serde_json::json!({
            "reference_audio": has_reference_audio.then_some("placeholder"),
        });
        MulacoverEffective::from_params(&params, self.clone())?;
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MulacoverEffective {
    pub reference_mode: ReferenceMode,
    pub temperature: f64,
    pub top_k: u32,
    pub guidance_scale: f64,
    pub num_inference_steps: u32,
    pub codec_guidance_scale: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bpm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub melody_file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chord_file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drum_file: Option<String>,
}

pub(crate) struct Request<'a> {
    lyrics: &'a str,
    style: &'a str,
    duration_sec: f64,
    seed: u32,
    options: MulacoverEffective,
}

impl<'a> Request<'a> {
    pub(crate) fn from_params(params: &'a Value) -> Result<Self> {
        let style = params["style"]
            .as_str()
            .map(str::trim)
            .filter(|style| !style.is_empty())
            .ok_or_else(|| message("MuLaCover requires a style description"))?;
        let lyrics = if params["instrumental"] == true {
            "[Intro]\n\n[Interlude]\n\n[Outro]"
        } else {
            params["lyrics"]
                .as_str()
                .filter(|lyrics| !lyrics.trim().is_empty())
                .ok_or_else(|| message("MuLaCover requires lyrics"))?
        };
        if style.contains('\0') || lyrics.contains('\0') {
            return Err(message("Invalid MuLaCover lyrics or style"));
        }
        let duration_sec = crate::audio_facts::requested_duration(params)
            .ok_or_else(|| message("Missing MuLaCover duration"))?;
        let seed = params["seed"]
            .as_u64()
            .and_then(|seed| u32::try_from(seed).ok())
            .ok_or_else(|| message("Missing or invalid MuLaCover seed"))?;
        let overrides = match params.get("mulacover") {
            None | Some(Value::Null) => MulacoverOptions::default(),
            Some(value) => serde_json::from_value(value.clone())
                .map_err(|_| message("Invalid MuLaCover generation options"))?,
        };
        Ok(Self {
            lyrics,
            style,
            duration_sec,
            seed,
            options: MulacoverEffective::from_params(params, overrides)?,
        })
    }

    pub(crate) fn effective(&self) -> &MulacoverEffective {
        &self.options
    }

    pub(crate) fn arguments(
        &self,
        model: &Path,
        reference: Option<&Path>,
        backend: &str,
    ) -> Result<Vec<String>> {
        let mut args = vec![
            "--log".into(),
            "--task".into(),
            "gen".into(),
            "--family".into(),
            "mulacover".into(),
            "--backend".into(),
            backend.into(),
            "--model".into(),
            model.to_string_lossy().into(),
            "--model-spec-override".into(),
            "embedded".into(),
        ];
        match self.options.reference_mode {
            ReferenceMode::Audio => {
                let reference =
                    reference.ok_or_else(|| message("Choose a WAV reference for MuLaCover"))?;
                args.extend(["--audio".into(), reference.to_string_lossy().into()]);
            }
            ReferenceMode::Midi => {
                if reference.is_some() {
                    return Err(message(
                        "MuLaCover MIDI conditioning cannot be mixed with reference audio",
                    ));
                }
            }
        }
        request_option(&mut args, "tags", self.style);
        request_option(&mut args, "duration_sec", self.duration_sec);
        args.extend(["--seed".into(), self.seed.to_string()]);
        request_option(&mut args, "lyrics", self.lyrics);
        request_option(&mut args, "temperature", self.options.temperature);
        request_option(&mut args, "top_k", self.options.top_k);
        request_option(&mut args, "guidance_scale", self.options.guidance_scale);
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
        if let Some(bpm) = self.options.bpm {
            request_option(&mut args, "bpm", bpm);
        }
        if let Some(path) = &self.options.melody_file {
            request_option(&mut args, "melody_file", path);
        }
        if let Some(path) = &self.options.chord_file {
            request_option(&mut args, "chord_file", path);
        }
        if let Some(path) = &self.options.drum_file {
            request_option(&mut args, "drum_file", path);
        }
        Ok(args)
    }
}

impl MulacoverEffective {
    fn from_params(params: &Value, overrides: MulacoverOptions) -> Result<Self> {
        let melody_file = optional_path(overrides.melody_file, "melody_file")?;
        let chord_file = optional_path(overrides.chord_file, "chord_file")?;
        let drum_file = optional_path(overrides.drum_file, "drum_file")?;
        let midi = melody_file.is_some() || chord_file.is_some() || drum_file.is_some();
        if midi && (melody_file.is_none() || chord_file.is_none()) {
            return Err(message(
                "MuLaCover MIDI conditioning requires melody and chord MIDI files",
            ));
        }
        let has_reference = params["reference_audio"]
            .as_str()
            .is_some_and(|id| !id.is_empty());
        if midi && has_reference {
            return Err(message(
                "MuLaCover MIDI conditioning cannot be mixed with reference audio",
            ));
        }
        let bpm = match overrides.bpm {
            Some(_) if midi => {
                return Err(message(
                    "MuLaCover BPM is a reference-audio tempo and is not used with MIDI",
                ));
            }
            Some(value) => Some(positive_f64(Some(value), 1.0, "bpm")?),
            None => None,
        };
        let nested_steps = overrides.num_inference_steps;
        let job_steps = params["inference_steps"]
            .as_u64()
            .and_then(|steps| u32::try_from(steps).ok())
            .filter(|steps| *steps > 0);
        let nested_guidance = overrides.guidance_scale;
        let job_guidance = params["cfg_scale"].as_f64();
        Ok(Self {
            reference_mode: if midi {
                ReferenceMode::Midi
            } else {
                ReferenceMode::Audio
            },
            temperature: positive_f64(overrides.temperature, DEFAULT_TEMPERATURE, "temperature")?,
            top_k: at_least_one(overrides.top_k, DEFAULT_TOP_K, "top_k")?,
            guidance_scale: positive_f64(
                nested_guidance.or(job_guidance),
                DEFAULT_GUIDANCE_SCALE,
                "guidance_scale",
            )?,
            num_inference_steps: bounded_steps(nested_steps.or(job_steps))?,
            codec_guidance_scale: positive_f64(
                overrides.codec_guidance_scale,
                DEFAULT_CODEC_GUIDANCE_SCALE,
                "codec_guidance_scale",
            )?,
            bpm,
            melody_file,
            chord_file,
            drum_file,
        })
    }
}

pub(crate) fn persist_effective_params(params: &mut Value) -> Result<()> {
    let request = Request::from_params(params)?;
    let mut options = serde_json::to_value(request.effective())?;
    options.as_object_mut().unwrap().remove("reference_mode");
    params["mulacover"] = options;
    Ok(())
}

fn request_option(args: &mut Vec<String>, key: &str, value: impl ToString) {
    args.push("--request-option".into());
    args.push(format!("{key}={}", value.to_string()));
}

fn optional_path(value: Option<String>, name: &str) -> Result<Option<String>> {
    let Some(path) = value.map(|path| path.trim().to_string()) else {
        return Ok(None);
    };
    if path.is_empty() {
        return Ok(None);
    }
    if path.contains('\0') {
        return Err(message(format!("Invalid MuLaCover {name}")));
    }
    Ok(Some(path))
}

fn positive_f64(value: Option<f64>, default: f64, name: &str) -> Result<f64> {
    let value = value.unwrap_or(default);
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(message(format!("Invalid MuLaCover {name}")))
    }
}

fn at_least_one(value: Option<u32>, default: u32, name: &str) -> Result<u32> {
    let value = value.unwrap_or(default);
    if value >= 1 {
        Ok(value)
    } else {
        Err(message(format!("Invalid MuLaCover {name}")))
    }
}

fn bounded_steps(value: Option<u32>) -> Result<u32> {
    let steps = at_least_one(value, DEFAULT_NUM_INFERENCE_STEPS, "num_inference_steps")?;
    if steps > crate::generation_limits::MAX_INFERENCE_STEPS {
        Err(message("Invalid MuLaCover num_inference_steps"))
    } else {
        Ok(steps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::Path;

    fn args(params: &Value) -> Vec<String> {
        Request::from_params(params)
            .unwrap()
            .arguments(
                Path::new(Q8_0_FILE),
                Some(Path::new("reference audio.wav")),
                "metal",
            )
            .unwrap()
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
            "style": "genre:[folk]; instrument:[piano,cello]",
            "lyrics": "[Verse]\nEin grüner Morgen",
            "duration": 12.5,
            "seed": 42,
            "reference_audio": "opaque-token",
        })
    }

    #[test]
    fn local_audio_is_the_only_reference_passed_to_the_runtime() {
        let mut params = base_params();
        params["melody_file"] = json!("untrusted.mid");
        let args = args(&params);
        assert!(args
            .windows(2)
            .any(|pair| pair == ["--audio", "reference audio.wav"]));
        assert!(!args.iter().any(|arg| arg.contains("untrusted.mid")));
        assert!(!args.iter().any(|arg| arg.starts_with("melody_file=")));
    }

    #[test]
    fn lyrics_and_style_cannot_be_interpreted_as_cli_flags() {
        let params = json!({
            "style": "--log",
            "lyrics": "--model",
            "duration": 10,
            "seed": 0,
            "reference_audio": "token",
        });
        let args = args(&params);
        assert!(args.iter().any(|arg| arg == "tags=--log"));
        assert!(args.iter().any(|arg| arg == "lyrics=--model"));
        assert_eq!(args.iter().filter(|arg| *arg == "--model").count(), 1);
    }

    #[test]
    fn legacy_jobs_without_mulacover_options_keep_the_pinned_runtime_defaults() {
        let args = args(&base_params());
        assert_eq!(
            request_value(&args, "tags"),
            "genre:[folk]; instrument:[piano,cello]"
        );
        assert_eq!(request_value(&args, "duration_sec"), "12.5");
        assert_eq!(request_value(&args, "lyrics"), "[Verse]\nEin grüner Morgen");
        assert_eq!(request_value(&args, "temperature"), "1");
        assert_eq!(request_value(&args, "top_k"), "250");
        assert_eq!(request_value(&args, "guidance_scale"), "1.5");
        assert_eq!(request_value(&args, "num_inference_steps"), "10");
        assert_eq!(request_value(&args, "codec_guidance_scale"), "1.25");
        assert!(!args.iter().any(|arg| arg.starts_with("bpm=")));
        assert!(!args.iter().any(|arg| arg == "--threads"));
        assert_eq!(
            Request::from_params(&base_params()).unwrap().effective(),
            &MulacoverEffective {
                reference_mode: ReferenceMode::Audio,
                temperature: DEFAULT_TEMPERATURE,
                top_k: DEFAULT_TOP_K,
                guidance_scale: DEFAULT_GUIDANCE_SCALE,
                num_inference_steps: DEFAULT_NUM_INFERENCE_STEPS,
                codec_guidance_scale: DEFAULT_CODEC_GUIDANCE_SCALE,
                bpm: None,
                melody_file: None,
                chord_file: None,
                drum_file: None,
            }
        );
    }

    #[test]
    fn a_non_default_temperature_reaches_the_runner_for_both_precisions() {
        let mut params = base_params();
        params["mulacover"] = json!({"temperature": 0.7, "num_inference_steps": 20});
        for file in [Q8_0_FILE, F16_FILE] {
            let args = Request::from_params(&params)
                .unwrap()
                .arguments(Path::new(file), Some(Path::new("reference.wav")), "metal")
                .unwrap();
            assert_eq!(request_value(&args, "temperature"), "0.7");
            assert_eq!(request_value(&args, "num_inference_steps"), "20");
            assert_eq!(request_value(&args, "top_k"), "250");
            assert!(args.windows(2).any(|pair| pair == ["--model", file]));
            assert!(args
                .windows(2)
                .any(|pair| pair == ["--model-spec-override", "embedded"]));
        }
    }

    #[test]
    fn shared_inference_fields_reach_the_runner_until_nested_options_override_them() {
        let mut params = base_params();
        params["inference_steps"] = json!(20);
        params["cfg_scale"] = json!(2.25);
        let first = args(&params);
        assert_eq!(request_value(&first, "num_inference_steps"), "20");
        assert_eq!(request_value(&first, "guidance_scale"), "2.25");
        params["mulacover"] = json!({"num_inference_steps": 16, "guidance_scale": 1.75});
        let overridden = args(&params);
        assert_eq!(request_value(&overridden, "num_inference_steps"), "16");
        assert_eq!(request_value(&overridden, "guidance_scale"), "1.75");
    }

    #[test]
    fn audio_bpm_and_midi_conditioning_are_mutually_exclusive_runner_modes() {
        let mut params = base_params();
        params["mulacover"] = json!({"bpm": 120});
        assert_eq!(request_value(&args(&params), "bpm"), "120");
        params["mulacover"] = json!({
            "melody_file": "melody.mid",
            "chord_file": "chords.mid",
            "drum_file": "drums.mid",
        });
        assert!(Request::from_params(&params).is_err());
        params.as_object_mut().unwrap().remove("reference_audio");
        let midi = Request::from_params(&params)
            .unwrap()
            .arguments(Path::new(Q8_0_FILE), None, "metal")
            .unwrap();
        assert!(!midi.iter().any(|arg| arg == "--audio"));
        assert_eq!(request_value(&midi, "melody_file"), "melody.mid");
        assert_eq!(request_value(&midi, "chord_file"), "chords.mid");
        assert_eq!(request_value(&midi, "drum_file"), "drums.mid");
        params["mulacover"] = json!({"melody_file": "melody.mid"});
        assert!(Request::from_params(&params).is_err());
        params["mulacover"] = json!({
            "melody_file": "melody.mid",
            "chord_file": "chords.mid",
            "bpm": 96
        });
        assert!(Request::from_params(&params).is_err());
    }

    #[test]
    fn persist_effective_params_fills_legacy_defaults_without_dropping_inputs() {
        let mut params = base_params();
        persist_effective_params(&mut params).unwrap();
        assert_eq!(params["lyrics"], "[Verse]\nEin grüner Morgen");
        assert_eq!(params["mulacover"]["temperature"], 1.0);
        assert_eq!(params["mulacover"]["top_k"], 250);
        Request::from_params(&params).unwrap();
        params["mulacover"]["temperature"] = json!(0.7);
        persist_effective_params(&mut params).unwrap();
        assert_eq!(params["mulacover"]["temperature"], 0.7);
        assert_eq!(params["mulacover"]["top_k"], 250);
    }

    #[test]
    fn validate_rejects_midi_mixed_with_a_wav_and_non_positive_temperature() {
        let midi = MulacoverOptions {
            melody_file: Some("melody.mid".into()),
            chord_file: Some("chords.mid".into()),
            ..Default::default()
        };
        assert!(midi.validate(true).is_err());
        assert!(midi.validate(false).is_ok());
        assert!(MulacoverOptions {
            temperature: Some(0.0),
            ..Default::default()
        }
        .validate(true)
        .is_err());
    }

    #[test]
    fn rejects_non_positive_sampling_values_and_unknown_fields() {
        let params = base_params();
        for (field, value) in [
            ("temperature", json!(0.0)),
            ("temperature", json!(-1.0)),
            ("guidance_scale", json!(0)),
            ("codec_guidance_scale", json!(0.0)),
            ("top_k", json!(0)),
            ("num_inference_steps", json!(0)),
            ("num_inference_steps", json!(201)),
            ("bpm", json!(0.0)),
        ] {
            let mut invalid = params.clone();
            invalid["mulacover"] = json!({ field: value });
            assert!(
                Request::from_params(&invalid).is_err(),
                "{field}: {invalid}"
            );
        }
        let mut unknown = params;
        unknown["mulacover"] = json!({"temperature": 0.7, "mystery": 1});
        assert!(Request::from_params(&unknown).is_err());
    }

    #[test]
    fn invalid_saved_inputs_are_rejected_before_launch() {
        for params in [
            json!({"style": "  ", "lyrics": "Words", "duration": 10, "seed": 0}),
            json!({"style": "folk", "lyrics": "  ", "duration": 10, "seed": 0}),
            json!({"style": "folk", "lyrics": "Words", "duration": 0, "seed": 0}),
            json!({"style": "folk", "lyrics": "Words", "duration": 10, "seed": -1}),
            json!({"style": "folk", "lyrics": "Words", "duration": 10, "seed": u64::from(u32::MAX) + 1}),
            json!({"style": "folk\0", "lyrics": "Words", "duration": 10, "seed": 0}),
            json!({"style": "folk", "lyrics": "Words\0", "duration": 10, "seed": 0}),
        ] {
            assert!(Request::from_params(&params).is_err());
        }
    }
}
