//! TURBO-CONTINUOUS settings, defaults and a non-default ace-server transport regression (#272).
#[path = "../src/ace_turbo_continuous.rs"]
mod ace_turbo_continuous;

use ace_turbo_continuous::{
    apply_family_runner_contract, defaults, effective_steps, lm_applies, matches,
    non_default_regression, persist_effective, precision, runner_payload, Requested, FAMILY, FILES,
    OPTIONAL_LM_FAMILIES, PRECISIONS, RECOMMENDED_CUSTOM_TIMESTEPS, WEIGHTS_REVISION,
};
use axum::{
    extract::Query,
    http::header::CONTENT_TYPE,
    routing::{get, post},
    Json, Router,
};
use music_generator::engine::client::EngineClient;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio_util::sync::CancellationToken;

#[path = "support/wav.rs"]
mod wav;

#[test]
fn family_covers_published_precisions_and_not_other_turbo_siblings() {
    let catalog = music_generator::catalog::catalog();
    assert_eq!(catalog.revision, WEIGHTS_REVISION);
    assert!(catalog
        .expert_families
        .iter()
        .any(|family| family == FAMILY));
    assert_eq!(PRECISIONS, ["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"]);
    assert_eq!(FILES.len(), PRECISIONS.len());
    for file in FILES {
        assert!(matches(file), "{file}");
        assert!(matches(&format!("/Users/me/models/{file}")));
        assert!(PRECISIONS.contains(&precision(file).unwrap()));
    }
    assert!(!matches("acestep-v15-turbo-Q8_0.gguf"));
    assert!(!matches("acestep-v15-turbo-shift1-Q8_0.gguf"));
    assert!(!matches("acestep-v15-turbo-shift3-BF16.gguf"));
    assert!(!matches("acestep-v15-sftturbo50-Q8_0.gguf"));
    assert!(!matches("acestep-v15-xl-turbo-Q8_0.gguf"));
    assert_eq!(
        OPTIONAL_LM_FAMILIES,
        [
            "acestep-5Hz-lm-0.6B",
            "acestep-5Hz-lm-1.7B",
            "acestep-5Hz-lm-4B"
        ]
    );
}

#[test]
fn missing_and_zero_requests_resolve_to_the_pinned_turbo_continuous_defaults() {
    let resolved = Requested::default().effective();
    assert_eq!(resolved.inference_steps, 8);
    assert_eq!(resolved.guidance_scale, 1.0);
    assert!(resolved.custom_timesteps.is_none());
    assert_eq!(resolved.lm_cfg_scale, 2.0);
    assert_eq!(resolved.lm_temperature, 0.85);
    assert!(resolved.use_cot_caption);
    assert_eq!(effective_steps(None), 8);
    assert_eq!(effective_steps(Some(0)), 8);
    assert_eq!(effective_steps(Some(12)), 12);
    assert_eq!(effective_steps(Some(201)), 200);
    assert_eq!(defaults().peak_clip, 0);
    assert_eq!(defaults().output_format, "wav16");
    assert!(lm_applies(None));
    assert!(!lm_applies(Some("cover")));
}

#[test]
fn validation_rejects_out_of_range_dit_and_lm_controls() {
    assert!(Requested::default().validate().is_ok());
    assert!(non_default_regression().validate().is_ok());
    assert_eq!(
        Requested {
            inference_steps: 201,
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "ace_turbo_continuous_invalid_steps"
    );
    assert_eq!(
        Requested {
            guidance_scale: Some(16.0),
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "ace_turbo_continuous_invalid_guidance"
    );
    assert_eq!(
        Requested {
            custom_timesteps: Some("1".into()),
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "ace_turbo_continuous_invalid_custom_timesteps"
    );
    assert!(Requested {
        custom_timesteps: Some(RECOMMENDED_CUSTOM_TIMESTEPS.into()),
        ..Requested::default()
    }
    .validate()
    .is_ok());
}

#[test]
fn persist_and_runner_payload_keep_a_non_default_twelve_step_job_without_shift() {
    let mut params = json!({
        "caption": "brushed drums, late-night trio",
        "lyrics": "[Verse]\nNight train",
        "duration": 30.0,
        "seed": 42,
        "inference_steps": 12,
        "guidance_scale": 1.5,
        "shift": 2.0,
        "lm_temperature": 0.65,
        "lm_cfg_scale": 2.5,
        "use_cot_caption": false,
        "model_selection": {
            "provider": "ace-step",
            "synthesis": "acestep-v15-turbo-continuous-Q8_0.gguf",
            "language": "acestep-5Hz-lm-0.6B-Q8_0.gguf"
        }
    });
    persist_effective(&mut params);
    assert_eq!(params["inference_steps"], 12);
    assert_eq!(params["guidance_scale"], 1.5);
    assert!(params.get("shift").is_none());
    let payload = runner_payload(
        &params,
        "acestep-5Hz-lm-0.6B-Q8_0.gguf",
        "acestep-v15-turbo-continuous-Q8_0.gguf",
    )
    .unwrap();
    assert_eq!(payload["inference_steps"], 12);
    assert_eq!(payload["guidance_scale"], 1.5);
    assert!(payload.get("shift").is_none());
    assert_eq!(payload["lm_cfg_scale"], 2.5);
    assert_eq!(payload["lm_temperature"], 0.65);
    assert_eq!(payload["use_cot_caption"], false);
    assert_eq!(payload["peak_clip"], 0);
    assert_eq!(payload["output_format"], "wav16");
    assert_eq!(
        payload["synth_model"],
        "acestep-v15-turbo-continuous-Q8_0.gguf"
    );
    assert_eq!(
        runner_payload(&params, "lm.gguf", "acestep-v15-turbo-Q8_0.gguf").unwrap_err(),
        "ace_turbo_continuous_unknown_weights"
    );
}

#[test]
fn custom_timesteps_override_steps_on_the_runner_payload() {
    let params = json!({
        "caption": "continuous piano",
        "inference_steps": 12,
        "custom_timesteps": RECOMMENDED_CUSTOM_TIMESTEPS,
        "model_selection": {
            "provider": "ace-step",
            "synthesis": "acestep-v15-turbo-continuous-BF16.gguf",
            "language": "acestep-5Hz-lm-1.7B-Q8_0.gguf"
        }
    });
    let payload = runner_payload(
        &params,
        "acestep-5Hz-lm-1.7B-Q8_0.gguf",
        "acestep-v15-turbo-continuous-BF16.gguf",
    )
    .unwrap();
    assert_eq!(payload["custom_timesteps"], RECOMMENDED_CUSTOM_TIMESTEPS);
    assert_eq!(payload["inference_steps"], 8);
    assert!(payload.get("shift").is_none());
}

#[test]
fn family_runner_contract_strips_shift_and_applies_custom_schedule_steps() {
    let params = json!({
        "inference_steps": 12,
        "guidance_scale": 1.5,
        "shift": 2.0,
        "custom_timesteps": RECOMMENDED_CUSTOM_TIMESTEPS,
    });
    let mut request = json!({
        "inference_steps": 12,
        "guidance_scale": 1.5,
        "shift": 2.0,
        "lm_model": "acestep-5Hz-lm-0.6B-Q8_0.gguf",
    });
    apply_family_runner_contract(
        &params,
        &mut request,
        "acestep-v15-turbo-continuous-Q8_0.gguf",
    );
    assert!(request.get("shift").is_none());
    assert_eq!(request["inference_steps"], 8);
    assert_eq!(request["guidance_scale"], 1.5);
    assert_eq!(request["custom_timesteps"], RECOMMENDED_CUSTOM_TIMESTEPS);
    let mut sibling = json!({"shift": 3.0, "inference_steps": 12});
    apply_family_runner_contract(&params, &mut sibling, "acestep-v15-turbo-Q8_0.gguf");
    assert_eq!(sibling["shift"], 3.0);
    assert_eq!(sibling["inference_steps"], 12);
}

#[tokio::test]
async fn editor_non_default_steps_reach_the_pinned_ace_server_transport() {
    let captured = Arc::new(Mutex::new(Vec::<(String, Value)>::new()));
    let seen = captured.clone();
    let lm_result = json!({
        "caption": "brushed drums, late-night trio",
        "duration": 30,
        "audio_codes": vec!["7"; 150].join(","),
        "lyrics": "[Verse]\nNight train",
    });
    let app = Router::new()
        .route(
            "/lm",
            post({
                let seen = seen.clone();
                move |Json(request): Json<Value>| {
                    let seen = seen.clone();
                    async move {
                        seen.lock().unwrap().push(("lm".into(), request.clone()));
                        assert_eq!(request["inference_steps"], 12);
                        assert_eq!(request["guidance_scale"], 1.5);
                        assert_eq!(request["lm_temperature"], 0.65);
                        assert_eq!(request["lm_cfg_scale"], 2.5);
                        assert_eq!(request["use_cot_caption"], false);
                        assert_eq!(
                            request["synth_model"],
                            "acestep-v15-turbo-continuous-Q8_0.gguf"
                        );
                        Json(json!({"id": "lm"}))
                    }
                }
            }),
        )
        .route(
            "/synth",
            post({
                let seen = seen.clone();
                move |Json(request): Json<Value>| {
                    let seen = seen.clone();
                    async move {
                        seen.lock().unwrap().push(("synth".into(), request.clone()));
                        assert_eq!(request["inference_steps"], 12);
                        assert_eq!(request["guidance_scale"], 1.5);
                        assert_eq!(
                            request["synth_model"],
                            "acestep-v15-turbo-continuous-Q8_0.gguf"
                        );
                        Json(json!({"id": "synth"}))
                    }
                }
            }),
        )
        .route(
            "/job",
            get({
                let lm_result = lm_result.clone();
                move |Query(query): Query<HashMap<String, String>>| {
                    let lm_result = lm_result.clone();
                    async move {
                        if !query.contains_key("result") {
                            (
                                [(CONTENT_TYPE, "application/json")],
                                serde_json::to_vec(&json!({"status": "done"})).unwrap(),
                            )
                        } else if query["id"] == "lm" {
                            (
                                [(CONTENT_TYPE, "application/json")],
                                serde_json::to_vec(&lm_result).unwrap(),
                            )
                        } else {
                            ([(CONTENT_TYPE, "audio/wav")], wav::tone(30.0))
                        }
                    }
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let client = EngineClient::new(base.clone(), base, 0.01, 1.0).unwrap();
    let params = json!({
        "caption": "brushed drums, late-night trio",
        "lyrics": "[Verse]\nNight train",
        "duration": 30.0,
        "seed": 42,
        "inference_steps": 12,
        "guidance_scale": 1.5,
        "lm_temperature": 0.65,
        "lm_cfg_scale": 2.5,
        "use_cot_caption": false,
        "model_selection": {
            "provider": "ace-step",
            "synthesis": "acestep-v15-turbo-continuous-Q8_0.gguf",
            "language": "acestep-5Hz-lm-0.6B-Q8_0.gguf"
        }
    });
    let (audio, extension, meta) = client
        .generate(
            &params,
            "acestep-5Hz-lm-0.6B-Q8_0.gguf",
            "acestep-v15-turbo-continuous-Q8_0.gguf",
            &CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap();
    server.abort();
    assert_eq!(audio, wav::tone(30.0));
    assert_eq!(extension, "wav");
    assert_eq!(meta["inference_steps"], 12);
    let calls = captured.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].0, "lm");
    assert_eq!(calls[1].0, "synth");
    assert_eq!(calls[0].1["inference_steps"], 12);
    assert_eq!(calls[1].1["inference_steps"], 12);
    assert_eq!(calls[1].1["guidance_scale"], 1.5);
    assert!(calls[1].1.get("shift").is_none());
}
