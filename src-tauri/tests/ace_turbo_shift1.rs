//! TURBO-SHIFT1 settings, defaults and a non-default ace-server transport regression (#273).
#[path = "../src/ace_turbo_shift1.rs"]
mod ace_turbo_shift1;

use ace_turbo_shift1::{
    defaults, effective_steps, lm_applies, matches, non_default_regression, persist_effective,
    precision, restore_shift, runner_payload, Requested, DEFAULT_SHIFT, ENGINE_AUTO_SHIFT,
    ENGINE_LABEL, ENGINE_SOURCE_REVISION, FAMILY, FILES, IS_TURBO, OPTIONAL_LM_FAMILIES,
    PRECISIONS, PROVIDER, WEIGHTS_REVISION,
};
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

#[path = "support/wav.rs"]
mod wav;

fn shift1_params() -> Value {
    json!({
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
            "synthesis": "acestep-v15-turbo-shift1-Q8_0.gguf",
            "language": "acestep-5Hz-lm-0.6B-Q8_0.gguf"
        }
    })
}

#[test]
fn family_covers_published_precisions_and_not_shift3_or_generic_turbo() {
    assert_eq!(FAMILY, "acestep-v15-turbo-shift1");
    assert_eq!(PROVIDER, "ace-step");
    assert!(IS_TURBO);
    assert_eq!(ENGINE_LABEL, "b7ba6d9-sandbox2-steps200");
    assert_eq!(
        ENGINE_SOURCE_REVISION,
        "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253"
    );
    assert_eq!(WEIGHTS_REVISION, "666ac70204440867d8c01ba4b119cc79c95b370a");
    assert_eq!(OPTIONAL_LM_FAMILIES.len(), 3);
    assert_eq!(PRECISIONS, ["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"]);
    assert_eq!(FILES.len(), PRECISIONS.len());
    for file in FILES {
        assert!(matches(file), "{file}");
        assert!(matches(&format!("/Users/me/models/{file}")));
        assert!(PRECISIONS.contains(&precision(file).unwrap()));
    }
    assert!(!matches("acestep-v15-turbo-shift3-Q8_0.gguf"));
    assert!(!matches("acestep-v15-turbo-Q8_0.gguf"));
    assert!(!matches("acestep-v15-turbo-continuous-Q8_0.gguf"));
    assert!(!matches("acestep-v15-sft-Q8_0.gguf"));
}

#[test]
fn omitted_shift_resolves_to_one_not_the_turbo_auto_three() {
    let resolved = Requested::default().effective();
    assert_eq!(resolved.inference_steps, 8);
    assert_eq!(resolved.guidance_scale, 1.0);
    assert_eq!(resolved.shift, DEFAULT_SHIFT);
    assert_eq!(resolved.shift, 1.0);
    assert_ne!(resolved.shift, ENGINE_AUTO_SHIFT);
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
fn legacy_jobs_without_shift_replay_the_pinned_turbo_auto() {
    assert_eq!(restore_shift(&json!({})), ENGINE_AUTO_SHIFT);
    assert_eq!(restore_shift(&json!({"shift": 0})), ENGINE_AUTO_SHIFT);
    assert_eq!(restore_shift(&json!({"ace": {"shift": 1.0}})), 1.0);
    assert_eq!(restore_shift(&json!({"shift": 2.0})), 2.0);
    let mut nested = json!({"ace": {"shift": 1.0, "guidance_scale": 1.5}});
    persist_effective(&mut nested);
    assert_eq!(nested["shift"], 1.0);
    assert_eq!(nested["guidance_scale"], 1.5);
    assert_eq!(nested["inference_steps"], 8);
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
        "ace_turbo_shift1_invalid_steps"
    );
    assert_eq!(
        Requested {
            guidance_scale: Some(16.0),
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "ace_turbo_shift1_invalid_guidance"
    );
    assert_eq!(
        Requested {
            shift: Some(6.0),
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "ace_turbo_shift1_invalid_shift"
    );
}

#[test]
fn persist_writes_shift_one_so_the_runner_cannot_auto_three() {
    let mut params = shift1_params();
    persist_effective(&mut params);
    assert_eq!(params["inference_steps"], 12);
    assert_eq!(params["guidance_scale"], 1.5);
    assert_eq!(params["shift"], 1.0);
    let payload = runner_payload(
        &params,
        "acestep-5Hz-lm-0.6B-Q8_0.gguf",
        "acestep-v15-turbo-shift1-Q8_0.gguf",
    )
    .unwrap();
    assert_eq!(payload["inference_steps"], 12);
    assert_eq!(payload["guidance_scale"], 1.5);
    assert_eq!(payload["shift"], 1.0);
    assert_eq!(payload["lm_cfg_scale"], 2.5);
    assert_eq!(payload["lm_temperature"], 0.65);
    assert_eq!(payload["use_cot_caption"], false);
    assert_eq!(payload["peak_clip"], 0);
    assert_eq!(payload["output_format"], "wav16");
    assert_eq!(payload["synth_model"], "acestep-v15-turbo-shift1-Q8_0.gguf");
    assert_eq!(
        runner_payload(&params, "lm.gguf", "acestep-v15-turbo-shift3-Q8_0.gguf").unwrap_err(),
        "ace_turbo_shift1_unknown_weights"
    );
    assert_eq!(
        runner_payload(&params, "", "acestep-v15-turbo-shift1-Q8_0.gguf").unwrap_err(),
        "ace_turbo_shift1_lm_required"
    );
}

#[tokio::test]
async fn editor_non_default_steps_and_shift1_reach_the_pinned_ace_server() {
    let mut params = shift1_params();
    persist_effective(&mut params);
    assert_eq!(params["shift"], 1.0);
    assert_eq!(params["inference_steps"], 12);

    let app = Router::new()
        .route(
            "/lm",
            post(|Json(request): Json<Value>| async move {
                assert_eq!(request["inference_steps"], 12);
                assert_eq!(request["shift"], 1.0);
                assert_eq!(request["guidance_scale"], 1.5);
                assert_eq!(request["lm_temperature"], 0.65);
                assert_eq!(request["lm_cfg_scale"], 2.5);
                assert_eq!(request["use_cot_caption"], false);
                assert_eq!(
                    request["synth_model"],
                    "acestep-v15-turbo-shift1-Q8_0.gguf"
                );
                Json(json!({"id": "lm"}))
            }),
        )
        .route(
            "/synth",
            post(|Json(request): Json<Value>| async move {
                assert_eq!(request["inference_steps"], 12);
                assert_eq!(request["shift"], 1.0);
                assert_eq!(request["guidance_scale"], 1.5);
                assert_eq!(
                    request["synth_model"],
                    "acestep-v15-turbo-shift1-Q8_0.gguf"
                );
                assert_eq!(
                    request["audio_codes"].as_str().unwrap().split(',').count(),
                    150
                );
                Json(json!({"id": "synth"}))
            }),
        )
        .route(
            "/job",
            get(move |Query(query): Query<HashMap<String, String>>| async move {
                if !query.contains_key("result") {
                    (
                        [(CONTENT_TYPE, "application/json")],
                        serde_json::to_vec(&json!({"status": "done"})).unwrap(),
                    )
                } else if query["id"] == "lm" {
                    (
                        [(CONTENT_TYPE, "application/json")],
                        serde_json::to_vec(&json!({
                            "caption": "brushed drums, late-night trio",
                            "duration": 30,
                            "audio_codes": vec!["7"; 150].join(","),
                            "lyrics": "[Verse]\nNight train",
                        }))
                        .unwrap(),
                    )
                } else {
                    let metadata = json!([{
                        "inference_steps_limit": 200,
                        "effective_inference_steps": 12
                    }]);
                    let mut body = format!(
                        "--result\r\nContent-Type: application/json\r\n\r\n{metadata}\r\n--result\r\nContent-Type: audio/wav\r\n\r\n"
                    )
                    .into_bytes();
                    body.extend(wav::tone(30.0));
                    body.extend(b"\r\n--result--\r\n");
                    ([(CONTENT_TYPE, "multipart/mixed; boundary=result")], body)
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let client = EngineClient::new(base.clone(), base, 0.01, 1.0).unwrap();
    let (audio, extension, meta) = client
        .generate(
            &params,
            "acestep-5Hz-lm-0.6B-Q8_0.gguf",
            "acestep-v15-turbo-shift1-Q8_0.gguf",
            &CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap();
    server.abort();
    assert_eq!(audio, wav::tone(30.0));
    assert_eq!(extension, "wav");
    assert_eq!(meta["inference_steps"], 12);
    assert_eq!(meta["shift"], 1.0);
    assert_eq!(meta["guidance_scale"], 1.5);
    assert_eq!(params["shift"], 1.0);
    assert_eq!(params["inference_steps"], 12);
}
