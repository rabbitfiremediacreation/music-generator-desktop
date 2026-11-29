use axum::{
    extract::Query,
    http::header::CONTENT_TYPE,
    routing::{get, post},
    Json, Router,
};
use music_generator::engine::client::EngineClient;
use serde_json::{json, Value};
use std::collections::HashMap;
use tokio_util::sync::CancellationToken;
#[path = "../src/ace_turbo_shift3.rs"]
mod ace_turbo_shift3;
#[path = "support/wav.rs"]
mod wav;

use ace_turbo_shift3::{
    defaults, effective_steps, lm_applies, matches, non_default_regression, persist_effective,
    precision, runner_payload, ENGINE_SOURCE_REVISION, ENGINE_WINDOWS_SOURCE_REVISION, FAMILY,
    FILES, IS_TURBO, MAX_DURATION, MAX_EXTENDED_DURATION, MIN_DURATION, OPTIONAL_LM_FAMILIES,
    PRECISIONS, PROVIDER, UI_LM_TEMPERATURE_MAX, UI_LM_TEMPERATURE_MIN,
};

fn regression_params() -> Value {
    let requested = non_default_regression();
    json!({
        "caption": "A lighthouse in the rain",
        "style": "quiet piano",
        "lyrics": "[Instrumental]",
        "duration": requested.duration,
        "seed": requested.seed,
        "inference_steps": requested.inference_steps,
        "lm_temperature": requested.lm_temperature,
        "use_cot_caption": requested.use_cot_caption,
        "model_selection": {
            "provider": "ace-step",
            "synthesis": "acestep-v15-turbo-shift3-Q6_K.gguf",
            "language": "acestep-5Hz-lm-0.6B-Q8_0.gguf"
        },
        "ace": {
            "shift": requested.shift,
            "guidance_scale": requested.guidance_scale,
            "lm_cfg_scale": requested.lm_cfg_scale
        }
    })
}

#[test]
fn family_covers_every_published_precision_and_rejects_siblings() {
    assert_eq!(FAMILY, "acestep-v15-turbo-shift3");
    assert_eq!(PROVIDER, "ace-step");
    assert!(IS_TURBO);
    assert_eq!(
        ENGINE_SOURCE_REVISION,
        "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253"
    );
    assert_eq!(
        ENGINE_WINDOWS_SOURCE_REVISION,
        "6013134c136d9fb4e970cf690e76925be9553da0"
    );
    assert_eq!(OPTIONAL_LM_FAMILIES.len(), 3);
    assert_eq!(
        (MIN_DURATION, MAX_DURATION, MAX_EXTENDED_DURATION),
        (10.0, 600.0, 900.0)
    );
    assert_eq!((UI_LM_TEMPERATURE_MIN, UI_LM_TEMPERATURE_MAX), (0.3, 1.5));
    assert_eq!(PRECISIONS, ["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"]);
    assert_eq!(FILES.len(), PRECISIONS.len());
    for file in FILES {
        assert!(matches(file), "{file}");
        assert!(PRECISIONS.contains(&precision(file).unwrap()), "{file}");
    }
    assert!(matches("models/acestep-v15-turbo-shift3-Q8_0.gguf"));
    for other in [
        "acestep-v15-turbo-Q8_0.gguf",
        "acestep-v15-turbo-shift1-Q8_0.gguf",
        "acestep-v15-turbo-continuous-Q8_0.gguf",
        "acestep-v15-base-Q8_0.gguf",
        "acestep-v15-sft-Q8_0.gguf",
        "acestep-v15-xl-turbo-Q8_0.gguf",
    ] {
        assert!(!matches(other), "{other}");
        assert!(precision(other).is_none(), "{other}");
    }
}

#[test]
fn catalog_pins_shift3_weights_at_eight_steps_for_all_precisions() {
    let catalog = music_generator::catalog::catalog();
    assert!(catalog
        .expert_families
        .iter()
        .any(|family| family == FAMILY));
    let files: Vec<_> = catalog
        .models
        .iter()
        .filter(|model| model.family == FAMILY)
        .collect();
    assert_eq!(files.len(), FILES.len());
    for (model, expected) in files.iter().zip(FILES) {
        assert_eq!(model.file, *expected);
        assert_eq!(model.provider, "ace-step");
        assert_eq!(model.role, "synthesis");
        assert_eq!(model.recommended_steps, Some(8));
        assert_eq!(precision(&model.file).unwrap(), model.precision);
    }
    assert_eq!(catalog.revision, ace_turbo_shift3::WEIGHTS_REVISION);
}

#[test]
fn omitted_fields_resolve_to_turbo_shift3_engine_autos() {
    let effective = ace_turbo_shift3::Requested::from_params(&json!({})).effective();
    let defaults = defaults();
    assert_eq!(effective.inference_steps, 8);
    assert_eq!(effective.shift, 3.0);
    assert_eq!(effective.guidance_scale, 1.0);
    assert_eq!(effective.lm_temperature, 0.85);
    assert_eq!(effective.lm_cfg_scale, 2.0);
    assert_eq!(effective.use_cot_caption, true);
    assert_eq!(effective.peak_clip, 0);
    assert_eq!(effective.output_format, "wav16");
    assert_eq!(effective, defaults);
    assert_eq!(effective_steps(None), 8);
    assert_eq!(effective_steps(Some(0)), 8);
    assert_eq!(effective_steps(Some(12)), 12);
    assert_eq!(effective_steps(Some(200)), 200);
    assert_eq!(effective_steps(Some(201)), 200);
}

#[test]
fn historical_jobs_without_shift_keep_previous_defaults() {
    let mut params = json!({
        "inference_steps": 8,
        "lm_temperature": 1.2,
        "use_cot_caption": false,
        "model_selection": { "synthesis": "acestep-v15-turbo-shift3-Q4_K_M.gguf" }
    });
    persist_effective(&mut params);
    assert_eq!(params["inference_steps"], 8);
    assert_eq!(params["shift"], 3.0);
    assert_eq!(params["guidance_scale"], 1.0);
    assert_eq!(params["lm_temperature"], 1.2);
    assert_eq!(params["use_cot_caption"], false);
    let zero = ace_turbo_shift3::Requested::from_params(&json!({"inference_steps": 0})).effective();
    assert_eq!(zero.inference_steps, 8);
    assert_eq!(zero.shift, 3.0);
}

#[test]
fn optional_lm_is_skipped_for_cover_and_required_for_text2music() {
    assert!(lm_applies(None));
    assert!(lm_applies(Some("text2music")));
    assert!(!lm_applies(Some("cover")));
    assert!(!lm_applies(Some("cover-nofsq")));
    assert!(!lm_applies(Some("lego")));
    let synth = "acestep-v15-turbo-shift3-Q8_0.gguf";
    let err = runner_payload(&json!({"caption": "piano"}), "", synth).unwrap_err();
    assert_eq!(err, "ace_turbo_shift3_lm_required");
    let cover = runner_payload(
        &json!({"caption": "piano", "task_type": "cover", "inference_steps": 12}),
        "",
        synth,
    )
    .unwrap();
    assert!(cover.get("lm_model").is_none());
    assert!(cover.get("lm_temperature").is_none());
    assert_eq!(cover["task_type"], "cover");
    assert_eq!(cover["inference_steps"], 12);
    assert_eq!(cover["shift"], 3.0);
}

#[test]
fn invalid_shift3_controls_are_rejected_without_clamping() {
    let mut requested = ace_turbo_shift3::Requested::default();
    requested.inference_steps = 201;
    assert_eq!(
        requested.validate().unwrap_err(),
        "ace_turbo_shift3_invalid_steps"
    );
    requested = ace_turbo_shift3::Requested {
        shift: Some(5.1),
        ..Default::default()
    };
    assert_eq!(
        requested.validate().unwrap_err(),
        "ace_turbo_shift3_invalid_shift"
    );
    requested = ace_turbo_shift3::Requested {
        guidance_scale: Some(-0.1),
        ..Default::default()
    };
    assert_eq!(
        requested.validate().unwrap_err(),
        "ace_turbo_shift3_invalid_guidance"
    );
    assert!(runner_payload(
        &json!({"caption": "piano"}),
        "lm.gguf",
        "acestep-v15-turbo-shift1-Q8_0.gguf"
    )
    .is_err());
}

#[test]
fn runner_payload_sends_explicit_shift3_defaults_and_non_defaults() {
    let synth = "acestep-v15-turbo-shift3-BF16.gguf";
    let auto = runner_payload(&json!({"caption": "piano", "seed": 7}), "lm.gguf", synth).unwrap();
    assert_eq!(auto["inference_steps"], 8);
    assert_eq!(auto["shift"], 3.0);
    assert_eq!(auto["guidance_scale"], 1.0);
    assert_eq!(auto["lm_seed"], 7);
    assert_eq!(auto["task_type"], "text2music");
    let requested = non_default_regression();
    let payload = runner_payload(&regression_params(), "lm.gguf", synth).unwrap();
    assert_eq!(payload["inference_steps"], 12);
    assert_eq!(payload["shift"], 4.0);
    assert_eq!(payload["guidance_scale"], 1.5);
    assert_eq!(payload["lm_cfg_scale"], 2.5);
    assert_eq!(payload["lm_temperature"], 0.65);
    assert_eq!(payload["use_cot_caption"], false);
    assert_eq!(payload["lm_seed"], requested.seed as u32);
}

#[tokio::test]
async fn non_default_shift3_steps_reach_lm_and_synth() {
    let params = regression_params();
    let requested = ace_turbo_shift3::Requested::from_params(&params);
    requested.validate().unwrap();
    let effective = requested.effective();
    assert_eq!(effective.inference_steps, 12);
    assert_eq!(effective.shift, 4.0);
    assert_eq!(effective.guidance_scale, 1.5);
    assert_eq!(effective.lm_cfg_scale, 2.5);
    assert_eq!(effective.lm_temperature, 0.65);

    let app = Router::new()
        .route(
            "/lm",
            post(|Json(request): Json<Value>| async move {
                assert_eq!(request["inference_steps"], 12);
                assert_eq!(request["shift"], 4.0);
                assert_eq!(request["guidance_scale"], 1.5);
                assert_eq!(request["lm_cfg_scale"], 2.5);
                assert_eq!(request["lm_temperature"], 0.65);
                assert_eq!(request["use_cot_caption"], false);
                assert_eq!(request["synth_model"], "acestep-v15-turbo-shift3-Q6_K.gguf");
                Json(json!({"id": "lm"}))
            }),
        )
        .route(
            "/synth",
            post(|Json(request): Json<Value>| async move {
                assert_eq!(request["inference_steps"], 12);
                assert_eq!(request["shift"], 4.0);
                assert_eq!(request["guidance_scale"], 1.5);
                assert_eq!(
                    request["audio_codes"].as_str().unwrap().split(',').count(),
                    150
                );
                Json(json!({"id": "synth"}))
            }),
        )
        .route(
            "/job",
            get(
                move |Query(query): Query<HashMap<String, String>>| async move {
                    if !query.contains_key("result") {
                        (
                            [(CONTENT_TYPE, "application/json")],
                            serde_json::to_vec(&json!({"status": "done"})).unwrap(),
                        )
                    } else if query["id"] == "lm" {
                        (
                            [(CONTENT_TYPE, "application/json")],
                            serde_json::to_vec(&json!({
                                "caption": "Different model description",
                                "duration": 85,
                                "audio_codes": vec!["7"; 425].join(","),
                            }))
                            .unwrap(),
                        )
                    } else {
                        ([(CONTENT_TYPE, "audio/wav")], wav::tone(30.0))
                    }
                },
            ),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let client = EngineClient::new(base.clone(), base, 0.01, 1.0).unwrap();
    let (audio, extension, meta) = client
        .generate(
            &params,
            "acestep-5Hz-lm-0.6B-Q8_0.gguf",
            "acestep-v15-turbo-shift3-Q6_K.gguf",
            &CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap();
    server.abort();
    assert_eq!(audio, wav::tone(30.0));
    assert_eq!(extension, "wav");
    assert_eq!(meta["inference_steps"], 12);
    assert_eq!(meta["shift"], 4.0);
    assert_eq!(meta["guidance_scale"], 1.5);
    assert_eq!(params["ace"]["shift"], 4.0);
    assert_eq!(params["inference_steps"], 12);
}
