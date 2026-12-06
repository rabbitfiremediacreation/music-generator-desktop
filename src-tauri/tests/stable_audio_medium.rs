use music_generator::engine::stable_audio_medium::{
    self, cli_arguments, effective, stored_params, DEFAULT_APG_SCALE, DEFAULT_GUIDANCE_SCALE,
    DEFAULT_INFERENCE_STEPS, SYNTHESIS_F16, SYNTHESIS_NATIVE, SYNTHESIS_Q8,
};
use serde_json::json;
use std::path::Path;

fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.windows(2).find_map(|pair| {
        (pair[0] == "--request-option" && pair[1].starts_with(&format!("{name}=")))
            .then(|| pair[1].split_once('=').unwrap().1)
    })
}

fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|pair| pair[0] == name)
        .map(|pair| pair[1].as_str())
}

/// Editor → job → audiocpp_cli regression: 16 steps and CFG 2 instead of the pinned 8 / 1.
fn non_default_job() -> serde_json::Value {
    json!({
        "caption": "late-night Rhodes and brushed drums",
        "duration": 45.0,
        "seed": 7,
        "inference_steps": 16,
        "stable_audio": {
            "guidance_scale": 2.0,
            "apg_scale": 1.5,
            "sampler_mode": "euler"
        },
        "model_selection": {
            "provider": "stable-audio-3",
            "synthesis": SYNTHESIS_NATIVE,
            "language": ""
        }
    })
}

#[test]
fn every_pinned_medium_precision_shares_the_same_request_contract() {
    let profile = stable_audio_medium::profile();
    assert_eq!(
        profile.synthesis,
        [SYNTHESIS_NATIVE, SYNTHESIS_Q8, SYNTHESIS_F16]
    );
    for synthesis in profile.synthesis {
        assert!(stable_audio_medium::matches(synthesis));
        let mut params = non_default_job();
        params["model_selection"]["synthesis"] = json!(synthesis);
        let args = cli_arguments(
            Path::new(&format!("stable-audio-3-medium/{synthesis}")),
            Path::new("model_specs/stable_audio.json"),
            "metal",
            &params,
        )
        .unwrap();
        assert_eq!(option(&args, "num_inference_steps"), Some("16"));
        assert_eq!(option(&args, "guidance_scale"), Some("2"));
        assert_eq!(flag(&args, "--family"), Some("stable_audio"));
        assert_eq!(flag(&args, "--backend"), Some("metal"));
    }
}

#[test]
fn non_default_steps_and_guidance_reach_the_audiocpp_cli_boundary() {
    let params = non_default_job();
    let resolved = effective(&params).unwrap();
    assert_eq!(resolved.inference_steps, 16);
    assert_eq!(resolved.guidance_scale, 2.0);
    assert_eq!(resolved.apg_scale, 1.5);
    assert_eq!(resolved.sampler_mode, "euler");
    assert_ne!(resolved.inference_steps, DEFAULT_INFERENCE_STEPS);
    assert_ne!(resolved.guidance_scale, DEFAULT_GUIDANCE_SCALE);
    assert_ne!(resolved.apg_scale, DEFAULT_APG_SCALE);

    let stored = stored_params(&params).unwrap();
    assert_eq!(stored["inference_steps"], 16);
    assert_eq!(stored["guidance_scale"], 2.0);
    assert_eq!(stored["duration"], 45.0);
    assert_eq!(stored["seed"], 7);

    let args = cli_arguments(
        Path::new("stable-audio-3-medium/model.safetensors"),
        Path::new("model_specs/stable_audio.json"),
        "metal",
        &params,
    )
    .unwrap();
    assert_eq!(
        args,
        [
            "--task",
            "gen",
            "--family",
            "stable_audio",
            "--backend",
            "metal",
            "--model",
            "stable-audio-3-medium/model.safetensors",
            "--model-spec-override",
            "model_specs/stable_audio.json",
            "--text",
            "TrackType: Music, VocalType: Instrumental, late-night Rhodes and brushed drums",
            "--request-option",
            "duration_sec=45",
            "--request-option",
            "num_inference_steps=16",
            "--request-option",
            "guidance_scale=2",
            "--request-option",
            "apg_scale=1.5",
            "--request-option",
            "sampler_mode=euler",
            "--session-option",
            "stable_audio.mem_saver=true",
            "--seed",
            "7",
        ]
    );
}

#[test]
fn historical_jobs_without_steps_replay_the_pinned_eight_step_default() {
    let params = json!({
        "caption": "ambient pad",
        "duration": 12.34567,
        "seed": 42
    });
    let args = cli_arguments(
        Path::new("stable-audio-3-medium/stable-audio-3-medium-q8_0.gguf"),
        Path::new("model_specs/stable_audio.json"),
        "metal",
        &params,
    )
    .unwrap();
    assert_eq!(option(&args, "duration_sec"), Some("12.34567"));
    assert_eq!(option(&args, "num_inference_steps"), Some("8"));
    assert_eq!(option(&args, "guidance_scale"), Some("1"));
    assert_eq!(option(&args, "apg_scale"), Some("1"));
    assert_eq!(option(&args, "sampler_mode"), Some("pingpong"));
    assert_eq!(flag(&args, "--seed"), Some("42"));
    assert!(flag(&args, "--audio").is_none());
}

#[test]
fn audio_input_mode_forwards_the_wav_and_edit_options() {
    let params = json!({
        "caption": "make it a club remix",
        "duration": 30,
        "seed": 3,
        "inference_steps": 12,
        "stable_audio": {
            "audio_input": "/tmp/ref.wav",
            "audio_input_kind": "init_audio",
            "init_noise_level": 0.4
        }
    });
    let args = cli_arguments(
        Path::new("stable-audio-3-medium/stable-audio-3-medium-f16.gguf"),
        Path::new("model_specs/stable_audio.json"),
        "metal",
        &params,
    )
    .unwrap();
    assert_eq!(flag(&args, "--audio"), Some("/tmp/ref.wav"));
    assert_eq!(option(&args, "audio_input_kind"), Some("init_audio"));
    assert_eq!(option(&args, "init_noise_level"), Some("0.4"));
    assert_eq!(option(&args, "num_inference_steps"), Some("12"));
}
