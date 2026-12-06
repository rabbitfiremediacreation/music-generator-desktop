//! Translate a queued MiniMax Music 3 song into one offline audio.cpp invocation.
use super::{native::WavJob, progress::Progress};
use crate::{
    audio_facts,
    error::{message, Result},
    generation_limits::MAX_INFERENCE_STEPS,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{borrow::Cow, path::Path};
use tokio_util::sync::CancellationToken;

#[cfg(test)]
const PINNED_RUNTIME_REVISION: &str = "f7ac446fb75e594a6913c846bea6c85b637f6ac0";
pub const DEFAULT_FLOW_STEPS: u32 = 30;
pub const DEFAULT_GUIDANCE_SCALE: f64 = 1.7;
pub const DEFAULT_AR_GUIDANCE_SCALE: f64 = 1.5;
pub const DEFAULT_TOP_K: u32 = 50;
pub const DEFAULT_FLOW_UNCOND_INTERVAL: u32 = 1;
pub const DEFAULT_FLOW_UNCOND_WARMUP: u32 = 2;
pub const DEFAULT_ENSEMBLE_TAKES: u32 = 1;
const DEFAULT_MEM_SAVER: bool = true;
const MAX_GUIDANCE_SCALE: f64 = 20.0;
const MAX_TOP_K: u32 = 4096;
const MAX_FLOW_FRAMES: u32 = 16_384;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MiniMaxWavFormat {
    #[default]
    Wav16,
    Wav24,
    Wav32,
}

impl MiniMaxWavFormat {
    fn runner_value(self) -> &'static str {
        match self {
            Self::Wav16 => "pcm16",
            Self::Wav24 => "pcm24",
            Self::Wav32 => "float32",
        }
    }
}

/// Per-job MiniMax request options. Absent fields keep the pinned CLI defaults.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct MiniMaxOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub num_inference_steps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guidance_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ar_guidance_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow_uncond_interval: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow_uncond_warmup: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ensemble_takes: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ensemble_prefix_frames: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flow_chunk_hop_frames: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mem_saver: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_format: Option<MiniMaxWavFormat>,
}

impl MiniMaxOptions {
    fn from_params(params: &Value) -> Result<Self> {
        let options = params
            .get("minimax")
            .filter(|value| !value.is_null())
            .map(|value| serde_json::from_value::<MiniMaxOptions>(value.clone()))
            .transpose()?
            .unwrap_or_default();
        options.validate()?;
        Ok(options)
    }

    pub fn validate(&self) -> Result<()> {
        if self
            .num_inference_steps
            .is_some_and(|steps| !(1..=MAX_INFERENCE_STEPS).contains(&steps))
            || self
                .guidance_scale
                .is_some_and(|scale| !valid_guidance(scale))
            || self
                .ar_guidance_scale
                .is_some_and(|scale| !valid_guidance(scale))
            || self.top_k.is_some_and(|k| !(1..=MAX_TOP_K).contains(&k))
            || self
                .flow_uncond_interval
                .is_some_and(|interval| interval > MAX_INFERENCE_STEPS)
            || self
                .flow_uncond_warmup
                .is_some_and(|warmup| warmup > MAX_INFERENCE_STEPS)
            || self
                .ensemble_prefix_frames
                .is_some_and(|frames| frames > MAX_FLOW_FRAMES)
            || self
                .flow_chunk_hop_frames
                .is_some_and(|frames| frames > MAX_FLOW_FRAMES)
        {
            return Err(message(
                "MiniMax-Music3 received invalid generation options",
            ));
        }
        if self
            .ensemble_takes
            .is_some_and(|takes| takes != DEFAULT_ENSEMBLE_TAKES)
        {
            return Err(message(
                "MiniMax-Music3 ensemble_takes must stay 1 because this adapter writes a single WAV",
            ));
        }
        Ok(())
    }

    pub(crate) fn store_effective(params: &mut Value) -> Result<()> {
        let mut options = Self::from_params(params)?;
        options
            .num_inference_steps
            .get_or_insert(DEFAULT_FLOW_STEPS);
        options.guidance_scale.get_or_insert(DEFAULT_GUIDANCE_SCALE);
        options
            .ar_guidance_scale
            .get_or_insert(DEFAULT_AR_GUIDANCE_SCALE);
        options.top_k.get_or_insert(DEFAULT_TOP_K);
        options
            .flow_uncond_interval
            .get_or_insert(DEFAULT_FLOW_UNCOND_INTERVAL);
        options
            .flow_uncond_warmup
            .get_or_insert(DEFAULT_FLOW_UNCOND_WARMUP);
        options.mem_saver.get_or_insert(DEFAULT_MEM_SAVER);
        options
            .output_format
            .get_or_insert(MiniMaxWavFormat::default());
        params["minimax"] = serde_json::to_value(options)?;
        Ok(())
    }

    fn append_request_options(&self, args: &mut Vec<String>) {
        append_option(args, "num_inference_steps", self.num_inference_steps);
        append_option(args, "guidance_scale", self.guidance_scale);
        append_option(args, "ar_guidance_scale", self.ar_guidance_scale);
        append_option(args, "top_k", self.top_k);
        append_option(args, "flow_uncond_interval", self.flow_uncond_interval);
        append_option(args, "flow_uncond_warmup", self.flow_uncond_warmup);
        append_option(args, "ensemble_takes", self.ensemble_takes);
        append_option(args, "ensemble_prefix_frames", self.ensemble_prefix_frames);
        append_option(args, "flow_chunk_hop_frames", self.flow_chunk_hop_frames);
    }
}

fn valid_guidance(scale: f64) -> bool {
    scale.is_finite() && scale > 0.0 && scale <= MAX_GUIDANCE_SCALE
}

fn append_option(args: &mut Vec<String>, key: &str, value: impl MiniMaxRequestValue) {
    if let Some(formatted) = value.into_request_value() {
        args.extend(["--request-option".into(), format!("{key}={formatted}")]);
    }
}

trait MiniMaxRequestValue {
    fn into_request_value(self) -> Option<String>;
}

impl MiniMaxRequestValue for Option<u32> {
    fn into_request_value(self) -> Option<String> {
        self.map(|value| value.to_string())
    }
}

impl MiniMaxRequestValue for Option<f64> {
    fn into_request_value(self) -> Option<String> {
        self.map(|value| value.to_string())
    }
}

struct Request<'a> {
    caption: &'a str,
    model_input: Option<&'a str>,
    lyrics: &'a str,
    instrumental: bool,
    duration: f64,
    seed: u32,
    options: MiniMaxOptions,
}

impl<'a> Request<'a> {
    fn from_params(params: &'a Value) -> Result<Self> {
        let instrumental = params["instrumental"] == true;
        Ok(Self {
            caption: text(params, "caption")?,
            model_input: crate::model_conditioning::saved(params),
            lyrics: if instrumental {
                "[Intro]\n\n[Instrumental]\n\n[Solo]\n\n[Outro]"
            } else {
                text(params, "lyrics")?
            },
            instrumental,
            duration: audio_facts::requested_duration(params)
                .ok_or_else(|| message("MiniMax-Music3 requires a positive duration"))?,
            seed: params["seed"]
                .as_u64()
                .and_then(|value| u32::try_from(value).ok())
                .ok_or_else(|| message("MiniMax-Music3 requires a nonnegative 32-bit seed"))?,
            options: MiniMaxOptions::from_params(params)?,
        })
    }

    fn arguments(&self, model: &Path, backend: &str, output: &Path) -> Vec<String> {
        let mut caption = self.model_input.map(Cow::Borrowed).unwrap_or_else(|| {
            crate::model_conditioning::minimax_text(self.caption, self.instrumental)
        });
        // audio.cpp scans all argument tokens for flags, including text argument values.
        if caption.starts_with("--") {
            caption.to_mut().insert(0, ' ');
        }
        let mut args = vec![
            "--task".into(),
            "gen".into(),
            "--family".into(),
            "minimax_music3".into(),
            "--mode".into(),
            "offline".into(),
            "--model".into(),
            model.to_string_lossy().into(),
            "--backend".into(),
            backend.into(),
            "--session-option".into(),
            "minimax_music3.language_model_gguf=language_model_q4_0.gguf".into(),
            "--session-option".into(),
            "minimax_music3.rvq_depth_decoder_gguf=rvq_depth_decoder_q8_0.gguf".into(),
            "--session-option".into(),
            "minimax_music3.flow_transformer_gguf=transformer_q4_0.gguf".into(),
            "--text".into(),
            caption.into_owned(),
            "--request-option".into(),
            format!("lyrics={}", self.lyrics),
            "--request-option".into(),
            format!("duration_sec={}", self.duration),
            "--request-option".into(),
            format!("seed={}", self.seed),
        ];
        if let Some(mem_saver) = self.options.mem_saver {
            args.extend([
                "--session-option".into(),
                format!("minimax_music3.mem_saver={mem_saver}"),
            ]);
        }
        self.options.append_request_options(&mut args);
        args.extend([
            "--out-format".into(),
            self.options
                .output_format
                .unwrap_or_default()
                .runner_value()
                .into(),
            "--out".into(),
            output.to_string_lossy().into(),
            "--metrics".into(),
        ]);
        args
    }
}

fn text<'a>(params: &'a Value, field: &str) -> Result<&'a str> {
    params[field]
        .as_str()
        .filter(|value| !value.trim().is_empty() && !value.contains('\0'))
        .ok_or_else(|| message(format!("MiniMax-Music3 requires valid {field} text")))
}

pub(crate) async fn generate(
    job: &WavJob<'_>,
    params: &Value,
    cancel: &CancellationToken,
    progress: impl Fn(Progress),
) -> Result<(Vec<u8>, String, Value)> {
    let request = Request::from_params(params)?;
    let (audio, extension, mut meta) = job
        .run(params, cancel, progress, |output| {
            request.arguments(job.model_folder, job.backend, output)
        })
        .await?;
    if request.instrumental {
        meta["instrumental_experimental"] = json!(true);
    } else {
        meta["lyrics"] = json!(request.lyrics);
    }
    meta["machine_generated"] = json!(true);
    meta["generated_by"] = json!("MiniMax-Music3");
    if params.get("minimax").is_some_and(|value| value.is_object()) {
        meta["minimax"] = serde_json::to_value(&request.options)?;
    }
    Ok((audio, extension, meta))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queued_description_and_style_reach_minimax_as_one_caption_beside_lyrics() {
        use super::super::conditioning_tests::{each_profile, option, LYRICS, TEXT_CASES};
        each_profile("minimax-music3", TEXT_CASES, |_, params, expected| {
            let args = Request::from_params(params).unwrap().arguments(
                Path::new("model"),
                "metal",
                Path::new("song.wav"),
            );
            assert_eq!(option(&args, "--text"), expected);
            assert!(args.contains(&format!("lyrics={LYRICS}")));
            assert_eq!(params["model_input"], expected);
        });
    }

    fn legacy_params() -> Value {
        json!({"caption": "Music", "lyrics": "[Verse]\nNight", "duration": 20, "seed": 1})
    }

    #[test]
    fn experimental_instrumental_survives_enqueue_and_sends_section_tags_and_wordless_guidance() {
        use crate::{
            admission::validate_saved_profile, catalog, db::Database, types::GenerateRequest,
        };

        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        let selection = catalog::catalog()
            .profiles
            .into_iter()
            .find(|profile| profile.selection.provider == "minimax-music3")
            .unwrap()
            .selection;
        let profile = catalog::generation_profile(&selection).unwrap();
        let request = GenerateRequest {
            model_selection: Some(selection.clone()),
            prompt: "Global Metadata: acoustic jazz\nArrangement: piano".into(),
            instrumental: true,
            duration: 10.0,
            seed: 41,
            ..Default::default()
        };
        let id = db
            .enqueue_with_profile(&request, Some(&profile))
            .unwrap()
            .remove(0);
        let params = db.song(&id).unwrap().params;
        assert_eq!(params["lyrics"], "[Instrumental]");
        assert_eq!(params["instrumental"], true);
        validate_saved_profile(&selection, &params).unwrap();
        let args = Request::from_params(&params).unwrap().arguments(
            Path::new("models"),
            "metal",
            Path::new("take.wav"),
        );
        assert!(args.windows(2).any(|pair| pair
            == [
                "--request-option",
                "lyrics=[Intro]\n\n[Instrumental]\n\n[Solo]\n\n[Outro]",
            ]));
        let caption = &args[args.iter().position(|arg| arg == "--text").unwrap() + 1];
        assert!(caption.starts_with(&request.prompt));
        assert!(caption.ends_with("Do not sing lyrics or intelligible words."));

        let mut legacy = params;
        legacy["instrumental"] = false.into();
        legacy["lyrics"] = "User's lyrics".into();
        let capabilities = legacy["generation_profile"]["capabilities"]
            .as_object_mut()
            .unwrap();
        capabilities.remove("instrumental_experimental");
        capabilities.insert("instrumental".into(), false.into());
        validate_saved_profile(&selection, &legacy).unwrap();
    }

    #[test]
    fn sends_the_complete_caption_and_lyrics_in_separate_arguments() {
        let caption = "Global Metadata: Synth-Pop, 110 BPM\nVocal Details: warm\nArrangement: keys";
        let lyrics = "[Verse]\nLichter glänzen = überm Meer\n[Chorus]\n--out bleibt Songtext";
        let params = json!({"caption": caption, "lyrics": lyrics, "duration": 27.5, "seed": 0});
        let request = Request::from_params(&params).unwrap();
        assert_eq!(
            request.arguments(
                Path::new("models with spaces"),
                "cuda",
                Path::new("song.wav")
            ),
            [
                "--task",
                "gen",
                "--family",
                "minimax_music3",
                "--mode",
                "offline",
                "--model",
                "models with spaces",
                "--backend",
                "cuda",
                "--session-option",
                "minimax_music3.language_model_gguf=language_model_q4_0.gguf",
                "--session-option",
                "minimax_music3.rvq_depth_decoder_gguf=rvq_depth_decoder_q8_0.gguf",
                "--session-option",
                "minimax_music3.flow_transformer_gguf=transformer_q4_0.gguf",
                "--text",
                caption,
                "--request-option",
                &format!("lyrics={lyrics}"),
                "--request-option",
                "duration_sec=27.5",
                "--request-option",
                "seed=0",
                "--out-format",
                "pcm16",
                "--out",
                "song.wav",
                "--metrics",
            ]
        );
    }

    #[test]
    fn old_jobs_omit_unset_minimax_request_options() {
        let params = json!({
            "caption": "Music",
            "lyrics": "[Verse]\nNight",
            "duration": 20,
            "seed": 1,
            "minimax": {}
        });
        let arguments = Request::from_params(&params).unwrap().arguments(
            Path::new("model"),
            "cuda",
            Path::new("song.wav"),
        );
        assert_eq!(
            PINNED_RUNTIME_REVISION,
            "f7ac446fb75e594a6913c846bea6c85b637f6ac0"
        );
        assert_eq!(
            (
                DEFAULT_FLOW_STEPS,
                DEFAULT_GUIDANCE_SCALE,
                DEFAULT_AR_GUIDANCE_SCALE,
                DEFAULT_TOP_K,
                DEFAULT_FLOW_UNCOND_INTERVAL,
                DEFAULT_FLOW_UNCOND_WARMUP
            ),
            (30, 1.7, 1.5, 50, 1, 2)
        );
        for option in [
            "num_inference_steps=",
            "guidance_scale=",
            "ar_guidance_scale=",
            "top_k=",
            "flow_uncond_interval=",
            "flow_uncond_warmup=",
            "ensemble_takes=",
            "ensemble_prefix_frames=",
            "flow_chunk_hop_frames=",
            "minimax_music3.mem_saver=",
        ] {
            assert!(
                !arguments.iter().any(|arg| arg.contains(option)),
                "{option} leaked into a legacy job: {arguments:?}"
            );
        }
    }

    #[test]
    fn forwards_a_non_default_flow_step_count_to_the_runner() {
        let params = json!({
            "caption": "Music",
            "lyrics": "[Verse]\nNight",
            "duration": 20,
            "seed": 7,
            "minimax": { "num_inference_steps": 48 }
        });
        let arguments = Request::from_params(&params).unwrap().arguments(
            Path::new("model"),
            "metal",
            Path::new("song.wav"),
        );
        assert!(arguments
            .windows(2)
            .any(|pair| pair == ["--request-option", "num_inference_steps=48"]));
        assert!(!arguments
            .iter()
            .any(|arg| arg.contains("guidance_scale=") || arg.contains("top_k=")));
        assert_eq!(
            arguments
                .windows(2)
                .find(|pair| pair[0] == "--request-option" && pair[1].starts_with("seed="))
                .unwrap()[1],
            "seed=7"
        );
    }

    #[test]
    fn persists_wav_and_memory_overrides_and_maps_them_to_runner_flags() {
        for (saved, runner_format) in [("wav16", "pcm16"), ("wav24", "pcm24"), ("wav32", "float32")]
        {
            let mut params = legacy_params();
            params["minimax"] = json!({"output_format": saved, "mem_saver": false});
            MiniMaxOptions::store_effective(&mut params).unwrap();
            assert_eq!(params["minimax"]["output_format"], saved);
            assert_eq!(params["minimax"]["mem_saver"], false);
            let arguments = Request::from_params(&params).unwrap().arguments(
                Path::new("model"),
                "metal",
                Path::new("song.wav"),
            );
            assert!(arguments
                .windows(2)
                .any(|pair| pair == ["--out-format", runner_format]));
            assert!(arguments
                .windows(2)
                .any(|pair| pair == ["--session-option", "minimax_music3.mem_saver=false"]));
        }
    }

    #[test]
    fn rejects_job_inputs_the_cli_cannot_represent() {
        let params = json!({"caption": "Music", "lyrics": "[Verse]\nNight", "duration": 20, "seed": u32::MAX});
        assert!(Request::from_params(&params).is_ok());
        for (field, value) in [
            ("caption", json!("  ")),
            ("caption", json!("Music\0")),
            ("lyrics", json!(null)),
            ("lyrics", json!("Night\0")),
            ("duration", json!(0)),
            ("seed", json!(-1)),
            ("seed", json!(u64::from(u32::MAX) + 1)),
        ] {
            let mut invalid = params.clone();
            invalid[field] = value;
            assert!(
                Request::from_params(&invalid).is_err(),
                "{field}: {invalid}"
            );
        }
        for options in [
            json!({"num_inference_steps": 0}),
            json!({"num_inference_steps": 201}),
            json!({"guidance_scale": 0}),
            json!({"ar_guidance_scale": -1}),
            json!({"top_k": 0}),
            json!({"ensemble_takes": 2}),
            json!({"output_format": "mp3"}),
            json!({"unknown": 1}),
        ] {
            let mut invalid = params.clone();
            invalid["minimax"] = options.clone();
            assert!(
                Request::from_params(&invalid).is_err(),
                "accepted {options}"
            );
        }
    }

    #[test]
    fn caption_cannot_be_interpreted_as_a_cli_flag() {
        let params =
            json!({"caption": "--help", "lyrics": "[Verse]\nNight", "duration": 20, "seed": 1});
        let arguments = Request::from_params(&params).unwrap().arguments(
            Path::new("model"),
            "cuda",
            Path::new("song.wav"),
        );
        assert!(!arguments.iter().any(|arg| arg == "--help"));
        assert!(arguments
            .windows(2)
            .any(|args| args == ["--text", " --help"]));
    }

    #[tokio::test]
    async fn a_cancelled_job_never_starts_the_runtime() {
        let data = tempfile::tempdir().unwrap();
        let job = WavJob {
            executable: &data.path().join("missing-runtime"),
            model_folder: &data.path().join("model"),
            data_root: data.path(),
            log_name: "generation.log",
            backend: "cuda",
            timeout: std::time::Duration::from_secs(60),
        };
        let cancel = CancellationToken::new();
        cancel.cancel();
        assert!(matches!(
            generate(&job, &legacy_params(), &cancel, |_| panic!(
                "cancelled job reported progress"
            ))
            .await,
            Err(crate::error::Error::Cancelled)
        ));
        assert!(data.path().read_dir().unwrap().next().is_none());
    }

    #[test]
    #[ignore = "requires a local audio.cpp executable and the verified MiniMax GGUF package"]
    fn generates_and_exports_a_real_wav() {
        use crate::{
            catalog, db::Database, inference_options::InferenceOptions, types::GenerateRequest,
        };
        use std::{env, fs, path::PathBuf, process::Command, time::Instant};

        let executable = PathBuf::from(env::var_os("MINIMAX_TEST_EXECUTABLE").unwrap());
        let models = PathBuf::from(env::var_os("MINIMAX_TEST_MODELS_DIR").unwrap());
        let backend = env::var("MINIMAX_TEST_BACKEND").unwrap();
        let output = PathBuf::from(env::var_os("MINIMAX_TEST_OUTPUT").unwrap());
        let duration =
            env::var("MINIMAX_TEST_DURATION").map_or(20.0, |value| value.parse::<f64>().unwrap());
        let seed = env::var("MINIMAX_TEST_SEED").map_or(41, |value| value.parse::<i64>().unwrap());
        let instrumental =
            env::var_os("MINIMAX_TEST_INSTRUMENTAL").is_some_and(|value| value == "1");
        let minimax = env::var("MINIMAX_TEST_OPTIONS")
            .ok()
            .map(|value| serde_json::from_str::<MiniMaxOptions>(&value).unwrap());
        let (caption, lyrics) = if instrumental {
            (
                "Global Metadata: acoustic jazz, steady 86 BPM\nArrangement: piano, upright bass and brushed drums",
                String::new(),
            )
        } else {
            (
                "Global Metadata: melodic indie folk, steady 86 BPM\nVocal Details: clear lead, close-miked\nArrangement: acoustic guitar, light drums, rising electric piano in the chorus",
                env::var_os("MINIMAX_TEST_LYRICS_FILE").map_or_else(
                    || "[Verse]\nThe city lights reflect along the bay\nThe trains have gone but we are here to stay\n[Chorus]\nWait for the morning, wait for the tide\nCarry the little light home tonight".into(),
                    |path| fs::read_to_string(path).unwrap(),
                ),
            )
        };
        let lyrics_output = output.with_extension("lyrics.txt");
        assert!(
            !output.exists() && !lyrics_output.exists(),
            "Choose a new output path"
        );
        let data = tempfile::tempdir().unwrap();
        let db = Database::open(data.path()).unwrap();
        let catalog = catalog::catalog();
        let selection = catalog
            .profiles
            .iter()
            .find(|profile| profile.selection.provider == "minimax-music3")
            .unwrap()
            .selection
            .clone();
        let profile = catalog::generation_profile(&selection).unwrap();
        let request = GenerateRequest {
            model_selection: Some(selection),
            title: "Wait for the Tide".into(),
            caption: caption.into(),
            lyrics,
            instrumental,
            duration,
            seed,
            inference_options: InferenceOptions {
                minimax,
                ..Default::default()
            },
            ..Default::default()
        };
        let id = db
            .enqueue_with_profile(&request, Some(&profile))
            .unwrap()
            .remove(0);
        let (claimed, params) = db.claim_next().unwrap().unwrap();
        assert_eq!(id, claimed);
        let wav_file = format!("{id}.wav");
        let songs = PathBuf::from(db.settings().unwrap().songs_dir);
        fs::create_dir_all(&songs).unwrap();
        let wav_path = songs.join(&wav_file);
        let mut arguments = Request::from_params(&params).unwrap().arguments(
            &models.join("MiniMax-Music3-GGUF"),
            &backend,
            &wav_path,
        );
        arguments.push("--log".into());
        let started = Instant::now();
        let status = Command::new(&executable)
            .current_dir(executable.parent().unwrap())
            .args(arguments)
            .status()
            .unwrap();
        assert!(status.success(), "audio.cpp exited with {status}");
        let runtime_seconds = started.elapsed().as_secs_f64();
        let audio = fs::read(&wav_path).unwrap();
        let wav = audio_facts::wav_facts(&audio).unwrap();
        match params["minimax"]["output_format"].as_str() {
            Some("wav24") => assert_eq!(wav.bits_per_sample, 24),
            Some("wav32") => {
                audio_facts::float_data(&mut std::io::Cursor::new(&audio)).unwrap();
            }
            _ => assert_eq!(wav.bits_per_sample, 16),
        }
        eprintln!(
            "{backend} runtime={runtime_seconds:.3}s, requested={duration}s, actual={:.3}s, {} Hz, {} channels, {}-bit PCM, {} bytes",
            wav.duration_seconds, wav.sample_rate_hz, wav.channels,
            wav.bits_per_sample, audio.len(),
        );
        let mut metadata =
            crate::engine::native::wav_metadata(&audio, &params, json!({"seed": params["seed"]}))
                .unwrap();
        if instrumental {
            metadata["instrumental_experimental"] = json!(true);
        } else {
            metadata["lyrics"] = params["lyrics"].clone();
        }
        assert!(db
            .finish_with_engine(&id, &wav_file, &metadata, &profile.provider)
            .unwrap());
        let saved = db.song(&id).unwrap();
        assert_eq!(saved.seed, request.seed);
        assert_eq!(saved.result_meta.unwrap()["duration"], wav.duration_seconds);
        db.export_audio(&id, &output).unwrap();
        assert_eq!(fs::read(&output).unwrap(), audio);
        if instrumental {
            assert_eq!(saved.lyrics.as_deref(), Some("[Instrumental]"));
        } else {
            db.export_lyrics(&id, &lyrics_output).unwrap();
            assert_eq!(
                fs::read_to_string(&lyrics_output).unwrap(),
                request.lyrics.trim()
            );
        }
    }
}
