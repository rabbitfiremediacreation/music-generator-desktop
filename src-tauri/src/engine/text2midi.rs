use super::{native::NativeJob, progress::Progress};
use crate::{
    catalog::ProviderProfile,
    error::{message, Result},
};
use midly::{MetaMessage, MidiMessage, Smf, TrackEventKind};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{path::Path, time::Duration};
use tokio_util::sync::CancellationToken;

pub const PINNED_RUNTIME_REVISION: &str = "f3245ee402b29ba00b86c6eb9813032f3f05954f";
pub const PINNED_MODEL_REVISION: &str = "9bc91479c4a9b08a9a28a7dcfb3f1a56ee2ded36";
pub const PINNED_ENCODER_REVISION: &str = "7bcac572ce56db69c1ea7c8af255c5d7c9672fc2";
pub const DEFAULT_MAX_TOKENS: u32 = 512;
pub const MAX_TOKENS: u32 = 2000;
pub const DEFAULT_TEMPERATURE: f64 = 1.0;
pub const MAX_TEMPERATURE: f64 = 2.0;
pub const PROMPT_TOKEN_LIMIT: u32 = 512;

/// Per-job Text2midi options. Absent fields keep the pinned runner defaults.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Text2midiOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
}

impl Text2midiOptions {
    fn from_params(params: &Value) -> Result<Self> {
        let options: Self = params
            .get("text2midi")
            .filter(|value| !value.is_null())
            .map(|value| serde_json::from_value(value.clone()))
            .transpose()?
            .unwrap_or_default();
        options.validate()?;
        Ok(options)
    }

    pub fn validate(&self) -> Result<()> {
        if self
            .max_tokens
            .is_some_and(|tokens| !(1..=MAX_TOKENS).contains(&tokens))
            || self
                .temperature
                .is_some_and(|temperature| !valid_temperature(temperature))
        {
            return Err(message("Text2midi received invalid generation options"));
        }
        Ok(())
    }

    fn append_flags(&self, args: &mut Vec<String>) {
        if let Some(tokens) = self.max_tokens {
            args.extend(["--max-tokens".into(), tokens.to_string()]);
        }
        if let Some(temperature) = self.temperature {
            args.extend(["--temperature".into(), temperature.to_string()]);
        }
    }

    pub(crate) fn store_effective(params: &mut Value) -> Result<()> {
        let options = Self::from_params(params)?;
        params["text2midi"] = serde_json::json!({
            "max_tokens": options.effective_max_tokens(),
            "temperature": options.effective_temperature(),
        });
        Ok(())
    }

    pub fn effective_max_tokens(&self) -> u32 {
        self.max_tokens.unwrap_or(DEFAULT_MAX_TOKENS)
    }

    pub fn effective_temperature(&self) -> f64 {
        self.temperature.unwrap_or(DEFAULT_TEMPERATURE)
    }
}

fn valid_temperature(temperature: f64) -> bool {
    temperature.is_finite() && (0.0..=MAX_TEMPERATURE).contains(&temperature)
}

struct Request<'a> {
    prompt: &'a str,
    seed: u32,
    options: Text2midiOptions,
}

impl<'a> Request<'a> {
    fn from_params(params: &'a Value) -> Result<Self> {
        let prompt = params["caption"]
            .as_str()
            .map(str::trim)
            .filter(|prompt| !prompt.is_empty())
            .ok_or_else(|| message("Enter a prompt for Text2midi"))?;
        let seed = params["seed"]
            .as_u64()
            .and_then(|seed| u32::try_from(seed).ok())
            .ok_or_else(|| message("Invalid Text2midi seed"))?;
        Ok(Self {
            prompt,
            seed,
            options: Text2midiOptions::from_params(params)?,
        })
    }

    fn arguments(&self, model_folder: &Path, output: &Path) -> Vec<String> {
        let mut args = vec![
            "--model-dir".into(),
            model_folder.to_string_lossy().into_owned(),
            format!("--prompt={}", self.prompt),
            "--output".into(),
            output.to_string_lossy().into_owned(),
            "--seed".into(),
            self.seed.to_string(),
        ];
        self.options.append_flags(&mut args);
        args
    }
}

pub async fn generate(
    profile: &ProviderProfile,
    resources: &Path,
    model_folder: &Path,
    data_root: &Path,
    params: &Value,
    cancel: &CancellationToken,
    progress: impl Fn(Progress),
) -> Result<(Vec<u8>, String, Value)> {
    let (runner, mut args) = match profile.runtime.packaged_runner(resources) {
        Some(runner) => {
            let args = packaged_arguments(&runner);
            (runner, args)
        }
        None => {
            let python = profile
                .runtime
                .interpreter(data_root)
                .ok_or_else(|| message("Text2midi runtime interpreter is not configured"))?;
            let script = profile.runtime.executable(resources);
            (
                python,
                vec![
                    "-E".into(),
                    "-s".into(),
                    "-B".into(),
                    script.to_string_lossy().into_owned(),
                ],
            )
        }
    };
    let request = Request::from_params(params)?;
    let platform = profile.platform(crate::hardware::inspect())?;
    let job = NativeJob {
        executable: &runner,
        model_folder,
        data_root,
        log_name: "text2midi.log",
        backend: &platform.backend,
        timeout: Duration::from_secs(20 * 60),
    };
    let (midi, mut meta) = job
        .run_file("mid", params, cancel, progress, |output| {
            args.extend(request.arguments(model_folder, output));
            args
        })
        .await?;
    meta["midi"] = inspect(&midi)?;
    meta["max_tokens"] = json!(request.options.effective_max_tokens());
    meta["temperature"] = json!(request.options.effective_temperature());
    if params
        .get("text2midi")
        .is_some_and(|value| value.is_object())
    {
        meta["text2midi"] = serde_json::to_value(&request.options)?;
    }
    Ok((midi, "mid".into(), meta))
}

/// The macOS plug-in starts its own script. Elsewhere the runner is a plain bundled CPython.
fn packaged_arguments(runner: &Path) -> Vec<String> {
    if cfg!(target_os = "macos") {
        return Vec::new();
    }
    let script = runner.with_file_name("text2midi.py");
    ["-I", "-B", "-X", "utf8", &script.to_string_lossy()]
        .map(String::from)
        .into()
}

fn inspect(bytes: &[u8]) -> Result<Value> {
    let midi =
        Smf::parse(bytes).map_err(|error| message(format!("Invalid MIDI output: {error}")))?;
    let mut note_tracks = 0;
    let mut note_count = 0;
    let mut tempo_events = 0;
    for track in midi.tracks {
        let mut track_notes = 0;
        for event in track {
            match event.kind {
                TrackEventKind::Midi {
                    message: MidiMessage::NoteOn { vel, .. },
                    ..
                } if vel.as_int() > 0 => track_notes += 1,
                TrackEventKind::Meta(MetaMessage::Tempo(tempo)) if tempo.as_int() > 0 => {
                    tempo_events += 1;
                }
                _ => {}
            }
        }
        note_count += track_notes;
        note_tracks += usize::from(track_notes > 0);
    }
    if note_count == 0 {
        return Err(message(
            "Text2midi produced no notes. Try another seed or prompt",
        ));
    }
    Ok(json!({
        "note_tracks": note_tracks,
        "notes": note_count,
        "tempo_events": tempo_events,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queued_description_and_style_reach_the_midi_runner_in_one_argument() {
        use super::super::conditioning_tests::{each_profile, TEXT_CASES};
        each_profile("text2midi", TEXT_CASES, |_, params, expected| {
            let args = Request::from_params(params)
                .unwrap()
                .arguments(Path::new("models"), Path::new("song.mid"));
            assert!(args.contains(&format!("--prompt={expected}")));
            assert_eq!(params["model_input"], expected);
        });
    }
    use midly::{Format, Header, Timing, TrackEvent};

    fn legacy_params() -> Value {
        json!({
            "caption": "A mellow jazz trio with brushed drums",
            "seed": 337
        })
    }

    #[test]
    fn old_jobs_omit_unset_token_and_temperature_flags() {
        let arguments = Request::from_params(&legacy_params())
            .unwrap()
            .arguments(Path::new("/models Musík"), Path::new("/work dir/song.mid"));
        assert_eq!(
            arguments,
            [
                "--model-dir",
                "/models Musík",
                "--prompt=A mellow jazz trio with brushed drums",
                "--output",
                "/work dir/song.mid",
                "--seed",
                "337",
            ]
        );
        assert!(!arguments
            .iter()
            .any(|arg| arg.contains("max-tokens") || arg.contains("temperature")));
        let empty = json!({
            "caption": "A mellow jazz trio with brushed drums",
            "seed": 337,
            "text2midi": {}
        });
        let arguments = Request::from_params(&empty)
            .unwrap()
            .arguments(Path::new("/models"), Path::new("/song.mid"));
        assert!(!arguments
            .iter()
            .any(|arg| arg.contains("max-tokens") || arg.contains("temperature")));
        assert_eq!(
            Request::from_params(&legacy_params())
                .unwrap()
                .options
                .effective_max_tokens(),
            DEFAULT_MAX_TOKENS
        );
        assert_eq!(
            Request::from_params(&legacy_params())
                .unwrap()
                .options
                .effective_temperature(),
            DEFAULT_TEMPERATURE
        );
    }

    #[test]
    fn forwards_a_non_default_max_token_count_to_the_runner() {
        let params = json!({
            "caption": "Slow piano waltz in A minor",
            "seed": 133,
            "text2midi": { "max_tokens": 768 }
        });
        let arguments = Request::from_params(&params)
            .unwrap()
            .arguments(Path::new("/models"), Path::new("/song.mid"));
        assert!(arguments
            .windows(2)
            .any(|pair| pair == ["--max-tokens", "768"]));
        assert!(!arguments.iter().any(|arg| arg.contains("temperature")));
        assert_eq!(
            Request::from_params(&params)
                .unwrap()
                .options
                .effective_max_tokens(),
            768
        );
        assert_eq!(
            Request::from_params(&params)
                .unwrap()
                .options
                .effective_temperature(),
            DEFAULT_TEMPERATURE
        );
    }

    #[test]
    fn forwards_a_non_default_temperature_to_the_runner() {
        let params = json!({
            "caption": "Slow piano waltz in A minor",
            "seed": 133,
            "text2midi": { "temperature": 0.7 }
        });
        let arguments = Request::from_params(&params)
            .unwrap()
            .arguments(Path::new("/models"), Path::new("/song.mid"));
        assert!(arguments
            .windows(2)
            .any(|pair| pair == ["--temperature", "0.7"]));
        assert!(!arguments.iter().any(|arg| arg.contains("max-tokens")));
    }

    #[test]
    fn rejects_out_of_range_token_and_temperature_options() {
        let base = json!({
            "caption": "Slow piano waltz in A minor",
            "seed": 133
        });
        for invalid in [
            json!({"max_tokens": 0}),
            json!({"max_tokens": 2001}),
            json!({"temperature": -0.1}),
            json!({"temperature": 2.01}),
            json!({"temperature": "hot"}),
        ] {
            let mut params = base.clone();
            params["text2midi"] = invalid;
            assert!(
                Request::from_params(&params).is_err(),
                "{params:?} should be rejected"
            );
        }
        let mut greedy = base.clone();
        greedy["text2midi"] = json!({"temperature": 0.0, "max_tokens": 2000});
        let request = Request::from_params(&greedy).unwrap();
        assert_eq!(request.options.effective_max_tokens(), 2000);
        assert_eq!(request.options.effective_temperature(), 0.0);
    }

    #[test]
    fn accepts_editable_notes_and_counts_tempo_metadata() {
        let tracks = vec![vec![
            TrackEvent {
                delta: 0.into(),
                kind: TrackEventKind::Meta(MetaMessage::Tempo(500_000.into())),
            },
            TrackEvent {
                delta: 0.into(),
                kind: TrackEventKind::Midi {
                    channel: 0.into(),
                    message: MidiMessage::NoteOn {
                        key: 60.into(),
                        vel: 100.into(),
                    },
                },
            },
            TrackEvent {
                delta: 96.into(),
                kind: TrackEventKind::Midi {
                    channel: 0.into(),
                    message: MidiMessage::NoteOn {
                        key: 60.into(),
                        vel: 0.into(),
                    },
                },
            },
            TrackEvent {
                delta: 0.into(),
                kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
            },
        ]];
        let score = Smf {
            header: Header::new(Format::SingleTrack, Timing::Metrical(96.into())),
            tracks,
        };
        let mut bytes = Vec::new();
        score.write_std(&mut bytes).unwrap();
        assert_eq!(
            inspect(&bytes).unwrap(),
            json!({ "note_tracks": 1, "notes": 1, "tempo_events": 1 })
        );
        assert!(inspect(&bytes[..14]).is_err());
        assert!(inspect(b"RIFF").is_err());
    }
}
