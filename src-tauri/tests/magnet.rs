//! MAGNeT Small 30s settings, defaults and a non-default runner-boundary regression (#286).
#[path = "../src/magnet.rs"]
mod magnet;

use magnet::{
    defaults, matches, matches_selection, non_default_regression, persist_effective, runner_argv,
    Requested, AUDIOCRAFT_REVISION, AUDIOCRAFT_VERSION, CHECKPOINT_REVISION, CODEBOOK_STAGES,
    CODEC_FRAME_RATE, DEFAULT_DECODING_STEPS, DEFAULT_SPAN_ARRANGEMENT, DEFAULT_TEMPERATURE,
    DESKTOP_RUNTIME, DEVICE, DURATION_SECONDS, PRECISION, PROFILE, RECOMMENDED_30S_DECODING_STEPS,
    RECOMMENDED_30S_SPAN, SAMPLE_RATE,
};
use serde_json::json;

#[test]
fn profile_is_the_pinned_cpu_pytorch_30s_checkpoint() {
    assert!(matches(PROFILE));
    assert!(matches_selection(
        "audiocraft",
        "audiocraft/magnet-small-30secs"
    ));
    assert!(!matches("musicgen-small"));
    assert!(!matches("magnet-small-10secs"));
    assert_eq!(AUDIOCRAFT_VERSION, "1.3.0");
    assert_eq!(
        AUDIOCRAFT_REVISION,
        "72cb16f9fb239e9cf03f7bd997198c7d7a67a01c"
    );
    assert_eq!(
        DESKTOP_RUNTIME,
        "72cb16f9fb239e9cf03f7bd997198c7d7a67a01c+desktop.1"
    );
    assert_eq!(
        CHECKPOINT_REVISION,
        "7d62a3ef839d51abb5f087ac72732d6f45301460"
    );
    assert_eq!(PRECISION, "PyTorch");
    assert_eq!(DEVICE, "cpu");
    assert_eq!(DURATION_SECONDS, 30.0);
    assert_eq!(SAMPLE_RATE, 32_000);
    assert_eq!(CODEC_FRAME_RATE, 50);
    assert_eq!(CODEBOOK_STAGES, 4);
    assert_eq!(defaults().temperature, DEFAULT_TEMPERATURE);
    assert_eq!(defaults().decoding_steps, DEFAULT_DECODING_STEPS);
    assert_eq!(defaults().span_arrangement, DEFAULT_SPAN_ARRANGEMENT);
    assert_eq!(RECOMMENDED_30S_DECODING_STEPS, [60, 10, 10, 10]);
    assert_eq!(RECOMMENDED_30S_SPAN, "stride1");
}

#[test]
fn omitted_magnet_fields_keep_the_previous_set_generation_params_defaults() {
    let resolved = Requested {
        duration: 30.0,
        seed: 0,
        ..Requested::default()
    }
    .effective()
    .unwrap();
    assert_eq!(resolved.temperature, 3.0);
    assert_eq!(resolved.decoding_steps, [20, 10, 10, 10]);
    assert_eq!(resolved.span_arrangement, "nonoverlap");
    assert!(resolved.use_sampling);
    assert_eq!(resolved.top_k, 0);
    assert_eq!(resolved.top_p, 0.9);
    assert_eq!(resolved.max_cfg_coef, 10.0);
    assert_eq!(resolved.min_cfg_coef, 1.0);
}

#[test]
fn validation_rejects_duration_and_stage_combinations_the_checkpoint_cannot_run() {
    assert_eq!(
        Requested {
            duration: 29.0,
            seed: 1,
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "magnet_invalid_duration"
    );
    assert_eq!(
        Requested {
            duration: 30.0,
            seed: -1,
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "magnet_invalid_seed"
    );
    assert_eq!(
        Requested {
            duration: 30.0,
            seed: 1,
            magnet: magnet::MagnetOptions {
                decoding_steps: Some(vec![20, 10, 10]),
                ..magnet::MagnetOptions::default()
            },
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "magnet_invalid_decoding_steps"
    );
    assert_eq!(
        Requested {
            duration: 30.0,
            seed: 1,
            magnet: magnet::MagnetOptions {
                min_cfg_coef: Some(8.0),
                max_cfg_coef: Some(4.0),
                ..magnet::MagnetOptions::default()
            },
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "magnet_invalid_cfg_anneal"
    );
}

#[test]
fn non_default_temperature_and_stages_reach_the_audiocraft_cli() {
    let requested = non_default_regression();
    let effective = requested.effective().unwrap();
    assert_eq!(effective.temperature, 1.5);
    assert_ne!(effective.temperature, DEFAULT_TEMPERATURE);
    assert_eq!(effective.decoding_steps, [60, 10, 10, 10]);
    assert_eq!(effective.span_arrangement, "stride1");
    assert_eq!(effective.generation_kwargs()["temperature"], 1.5);
    assert!(effective.generation_kwargs().get("duration").is_none());
    assert!(effective.generation_kwargs().get("temp").is_none());

    let mut params = json!({
        "caption": "Bright instrumental disco; bass & drums",
        "duration": 30.0,
        "seed": 42,
        "magnet": {
            "temperature": 1.5,
            "decoding_steps": [60, 10, 10, 10],
            "span_arrangement": "stride1"
        }
    });
    persist_effective(&mut params).unwrap();
    assert_eq!(params["magnet"]["temperature"], 1.5);
    assert_eq!(params["magnet"]["decoding_steps"], json!([60, 10, 10, 10]));

    let argv = runner_argv("/models AudioCraft", &params).unwrap();
    assert_eq!(
        &argv[..9],
        [
            "--profile",
            "magnet-small-30secs",
            "--models-dir",
            "/models AudioCraft",
            "--prompt=Bright instrumental disco; bass & drums",
            "--duration",
            "30",
            "--seed",
            "42",
        ]
    );
    let temperature = argv
        .iter()
        .position(|flag| flag == "--temperature")
        .unwrap();
    assert_eq!(argv[temperature + 1], "1.5");
    let steps = argv
        .iter()
        .position(|flag| flag == "--decoding-steps")
        .unwrap();
    assert_eq!(argv[steps + 1], "60,10,10,10");
    let span = argv
        .iter()
        .position(|flag| flag == "--span-arrangement")
        .unwrap();
    assert_eq!(argv[span + 1], "stride1");
}

#[test]
fn legacy_jobs_without_magnet_fields_persist_the_old_api_defaults() {
    let mut params = json!({
        "caption": "slow analog pad",
        "duration": 30.0,
        "seed": 133
    });
    persist_effective(&mut params).unwrap();
    assert_eq!(params["magnet"]["temperature"], 3.0);
    assert_eq!(params["magnet"]["decoding_steps"], json!([20, 10, 10, 10]));
    assert_eq!(params["magnet"]["span_arrangement"], "nonoverlap");
}
