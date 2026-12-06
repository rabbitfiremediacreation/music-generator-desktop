//! Small SFX settings, defaults and a non-default audio.cpp runner-boundary regression (#292).
#[path = "../src/stable_small_sfx.rs"]
mod stable_small_sfx;

use music_generator::catalog::{self, Acquisition, Selection};
use serde_json::{json, Value};
use stable_small_sfx::{
    matches, non_default_regression, persist_effective, precision, runner_arguments, Requested,
    AUDIO_CAPABILITY, DEFAULT_DURATION, DEFAULT_GUIDANCE, DEFAULT_SAMPLER_MODE, DEFAULT_STEPS,
    FAMILY, FILES, MAX_DURATION, MAX_SEED, MIN_DURATION, PINNED_CHECKPOINT_REVISION,
    PINNED_GGUF_REVISION, PINNED_RUNTIME_NAME, PINNED_RUNTIME_REVISION, PINNED_RUNTIME_SOURCE,
    PINNED_SPEC, PRECISIONS, PROVIDER, SYNTHESIS,
};

fn option<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let prefix = format!("{name}=");
    args.windows(2).find_map(|pair| {
        (pair[0] == "--request-option" && pair[1].starts_with(&prefix))
            .then(|| pair[1][prefix.len()..].as_ref())
    })
}

fn sfx_params(requested: &Requested) -> Value {
    json!({
        "caption": requested.caption,
        "duration": requested.duration,
        "seed": requested.seed,
        "inference_steps": requested.inference_steps,
        "cfg_scale": requested.guidance_scale,
        "sampler_mode": requested.sampler_mode,
        "model_selection": {
            "provider": "stable-audio-3",
            "synthesis": SYNTHESIS[0],
            "language": ""
        }
    })
}

#[test]
fn family_covers_published_gguf_precisions_and_not_music_or_medium() {
    assert_eq!(PRECISIONS, ["Q8_0", "F16"]);
    assert_eq!(FILES.len(), PRECISIONS.len());
    for (file, synthesis) in FILES.iter().zip(SYNTHESIS) {
        assert!(matches(file), "{file}");
        assert!(matches(synthesis), "{synthesis}");
        assert!(PRECISIONS.contains(&precision(file).unwrap()));
    }
    assert!(!matches("stable-audio-3-small-music-q8_0"));
    assert!(!matches("stable-audio-3-medium-f16"));
    assert!(!matches("stable-audio-3-small-music/model.safetensors"));
}

#[test]
fn catalog_pins_sfx_runtime_precision_duration_and_seed_range() {
    let catalog = catalog::catalog();
    for (synthesis, expected_precision) in SYNTHESIS.iter().zip(PRECISIONS) {
        let selection = Selection {
            provider: "stable-audio-3".into(),
            synthesis: (*synthesis).into(),
            language: String::new(),
        };
        let profile = catalog.profile(&selection).unwrap();
        assert_eq!(profile.name, "Stable Audio 3 Small SFX");
        assert_eq!(profile.acquisition, Acquisition::Manual);
        assert_eq!(selection.provider, PROVIDER);
        assert_eq!(profile.capabilities.min_duration, MIN_DURATION as u32);
        assert_eq!(profile.capabilities.max_duration, MAX_DURATION as u32);
        assert_eq!(profile.capabilities.max_seed, Some(MAX_SEED));
        assert_eq!(profile.capabilities.max_variants, 1);
        assert!(profile.capabilities.prompt && profile.capabilities.instrumental);
        assert!(!profile.capabilities.lyrics && !profile.capabilities.advanced);
        assert!(!profile.capabilities.reference_audio);
        assert_eq!(profile.runtime.name, PINNED_RUNTIME_NAME);
        assert_eq!(profile.runtime.revision, PINNED_RUNTIME_REVISION);
        assert_eq!(profile.runtime.source, PINNED_RUNTIME_SOURCE);
        assert_eq!(
            profile.runtime.executable,
            "engine/providers/audio.cpp/audiocpp_cli"
        );
        assert_eq!(
            profile.upstream_sources[0].revision,
            PINNED_CHECKPOINT_REVISION
        );
        let files = catalog.required(&selection).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].precision, *expected_precision);
        assert_eq!(
            files[0].source.as_ref().unwrap().revision,
            PINNED_GGUF_REVISION
        );
        assert_eq!(files[0].family, FAMILY);
    }
}

#[test]
fn omitted_and_zero_sampling_resolve_to_the_pinned_sfx_defaults() {
    let requested = Requested {
        caption: "door slam".into(),
        duration: DEFAULT_DURATION,
        seed: 1,
        inference_steps: 0,
        ..Requested::default()
    };
    let effective = requested.effective();
    assert_eq!(effective.inference_steps, DEFAULT_STEPS);
    assert_eq!(effective.guidance_scale, DEFAULT_GUIDANCE);
    assert_eq!(effective.sampler_mode, DEFAULT_SAMPLER_MODE);
    assert_eq!(effective.audio_task, "sfx");
    assert_eq!(AUDIO_CAPABILITY, "prompt_generation");
    assert_eq!(effective.duration, 8.0);
    let mut params = json!({
        "caption": "door slam",
        "duration": 8.0,
        "seed": 1,
        "inference_steps": 0
    });
    persist_effective(&mut params);
    assert_eq!(params["inference_steps"], 8);
    assert_eq!(params["cfg_scale"], 1.0);
    assert_eq!(params["sampler_mode"], "pingpong");
}

#[test]
fn validation_rejects_sfx_out_of_range_and_music_edit_modes() {
    assert!(Requested {
        caption: "rain".into(),
        duration: 7.0,
        seed: 0,
        ..Requested::default()
    }
    .validate()
    .is_ok());
    assert_eq!(
        Requested {
            caption: "rain".into(),
            duration: 10.01,
            seed: 0,
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "stable_small_sfx_invalid_duration"
    );
    assert_eq!(
        Requested {
            caption: "rain".into(),
            duration: 4.99,
            seed: 0,
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "stable_small_sfx_invalid_duration"
    );
    assert_eq!(
        Requested {
            caption: "rain".into(),
            duration: 7.0,
            seed: u64::from(MAX_SEED) + 1,
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "stable_small_sfx_invalid_seed"
    );
    assert_eq!(
        Requested {
            caption: "rain".into(),
            duration: 7.0,
            seed: 0,
            inference_steps: 201,
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "stable_small_sfx_invalid_steps"
    );
    assert_eq!(
        Requested {
            caption: "rain".into(),
            duration: 7.0,
            seed: 0,
            guidance_scale: Some(15.1),
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "stable_small_sfx_invalid_guidance"
    );
    assert_eq!(
        Requested {
            caption: "rain".into(),
            duration: 7.0,
            seed: 0,
            sampler_mode: Some("heun".into()),
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "stable_small_sfx_invalid_sampler"
    );
    let edit = json!({
        "caption": "extend the hit",
        "duration": 7.0,
        "seed": 1,
        "audio_input": "clip.wav",
        "audio_input_kind": "init_audio"
    });
    assert_eq!(
        runner_arguments(FILES[0], "model_specs/stable_audio.json", "metal", &edit).unwrap_err(),
        "stable_small_sfx_edit_unsupported"
    );
}

#[test]
fn editor_non_default_sfx_values_reach_the_audio_cpp_argv() {
    let requested = non_default_regression();
    requested.validate().unwrap();
    let mut params = sfx_params(&requested);
    persist_effective(&mut params);
    assert_eq!(params["duration"], 7.0);
    assert_eq!(params["inference_steps"], 12);
    assert_eq!(params["cfg_scale"], 4.5);
    assert_eq!(params["sampler_mode"], "euler");
    assert_eq!(params["seed"], 42);

    let args = runner_arguments(FILES[0], PINNED_SPEC, "metal", &params).unwrap();
    assert!(args
        .windows(2)
        .any(|pair| pair == ["--text", "oncoming train, wet rails, close stereo pass"]));
    assert!(!args.iter().any(|arg| arg.contains("TrackType: Music")));
    assert!(args.windows(2).any(|pair| pair == ["--model", FILES[0]]));
    assert!(args
        .windows(2)
        .any(|pair| pair == ["--family", "stable_audio"]));
    assert!(args
        .windows(2)
        .any(|pair| pair == ["--session-option", "stable_audio.mem_saver=true"]));
    assert_eq!(option(&args, "duration_sec"), Some("7"));
    assert_eq!(option(&args, "num_inference_steps"), Some("12"));
    assert_eq!(option(&args, "guidance_scale"), Some("4.5"));
    assert_eq!(option(&args, "sampler_mode"), Some("euler"));
    assert!(args.windows(2).any(|pair| pair == ["--seed", "42"]));
    assert_eq!(
        runner_arguments(
            "stable-audio-3-small-music-q8_0.gguf",
            PINNED_SPEC,
            "metal",
            &json!({"caption": "x", "duration": 7.0, "seed": 1, "model_selection": {"synthesis": "stable-audio-3-small-music-q8_0"}})
        )
        .unwrap_err(),
        "stable_small_sfx_unknown_weights"
    );
}

#[test]
fn default_sfx_job_always_forwards_sampler_mode_pingpong() {
    let args = runner_arguments(
        FILES[1],
        PINNED_SPEC,
        "metal",
        &json!({"caption": "coin drop", "duration": 5, "seed": 0}),
    )
    .unwrap();
    assert_eq!(option(&args, "duration_sec"), Some("5"));
    assert_eq!(option(&args, "num_inference_steps"), Some("8"));
    assert_eq!(option(&args, "guidance_scale"), Some("1"));
    assert_eq!(option(&args, "sampler_mode"), Some("pingpong"));
    assert!(args.windows(2).any(|pair| pair == ["--text", "coin drop"]));
}
