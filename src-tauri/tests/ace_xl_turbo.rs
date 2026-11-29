//! XL-TURBO settings, defaults and a non-default ace-server transport regression (#278).
#[path = "../src/ace_xl_turbo.rs"]
mod ace_xl_turbo;

use ace_xl_turbo::{
    defaults, effective_steps, guidance_oversaturates_turbo, lm_applies, matches,
    non_default_regression, persist_effective, precision, runner_payload, Requested,
    CATALOG_RECOMMENDED_STEPS, ENGINE_SOURCE_REVISION, EXPERT_ONLY, FILES, PRECISIONS,
    WEIGHTS_REVISION,
};
use axum::{
    extract::Query,
    http::header::CONTENT_TYPE,
    routing::{get, post},
    Json, Router,
};
use music_generator::{
    catalog::{self, Selection},
    engine::client::EngineClient,
    generation_limits,
};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio_util::sync::CancellationToken;

#[path = "support/wav.rs"]
mod wav;

fn xl_turbo(synthesis: &str) -> Selection {
    Selection {
        provider: "ace-step".into(),
        synthesis: synthesis.into(),
        language: "acestep-5Hz-lm-0.6B-Q8_0.gguf".into(),
    }
}

#[test]
fn family_covers_published_precisions_and_not_standard_turbo_or_xl_sft() {
    assert_eq!(PRECISIONS, ["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"]);
    assert_eq!(FILES.len(), PRECISIONS.len());
    assert_eq!(WEIGHTS_REVISION, "666ac70204440867d8c01ba4b119cc79c95b370a");
    assert_eq!(
        ENGINE_SOURCE_REVISION,
        "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253"
    );
    assert!(EXPERT_ONLY);
    assert_eq!(CATALOG_RECOMMENDED_STEPS, 8);
    for file in FILES {
        assert!(matches(file), "{file}");
        assert!(matches(&format!("/Users/me/models/{file}")));
        assert!(PRECISIONS.contains(&precision(file).unwrap()));
    }
    assert!(!matches("acestep-v15-turbo-Q8_0.gguf"));
    assert!(!matches("acestep-v15-xl-sftturbo50-Q8_0.gguf"));
    assert!(!matches("acestep-v15-xl-sft-Q8_0.gguf"));
    assert!(!matches("acestep-v15-xl-base-Q8_0.gguf"));
}

#[test]
fn catalog_pins_all_five_precisions_as_expert_turbo_with_eight_steps() {
    let catalog = catalog::catalog();
    assert!(catalog
        .expert_families
        .iter()
        .any(|family| family == "acestep-v15-xl-turbo"));
    let assets: Vec<_> = catalog
        .models
        .iter()
        .filter(|model| model.family == "acestep-v15-xl-turbo")
        .collect();
    assert_eq!(assets.len(), FILES.len());
    for file in FILES {
        let asset = assets.iter().find(|model| model.file == *file).unwrap();
        assert_eq!(asset.provider, "ace-step");
        assert_eq!(asset.role, "synthesis");
        assert_eq!(asset.recommended_steps, Some(8));
        assert_eq!(generation_limits::effective_steps(None, file), 8, "{file}");
        assert_eq!(generation_limits::effective_steps(Some(0), file), 8);
        assert_eq!(generation_limits::effective_steps(Some(12), file), 12);
        let required = catalog.required(&xl_turbo(file)).unwrap();
        assert!(required.iter().any(|model| model.file == *file));
        assert!(required.iter().any(|model| model.role == "language"));
        assert!(required.iter().any(|model| model.role == "dependency"
            && (model.family == "vae" || model.family == "Qwen3-Embedding-0.6B")));
    }
    let selection = xl_turbo(FILES[4]);
    catalog.ensure_allowed(&selection, true, None).unwrap();
    assert_eq!(
        catalog
            .ensure_allowed(&selection, false, None)
            .unwrap_err()
            .to_string(),
        "expert_mode_required"
    );
}

#[test]
fn missing_and_zero_requests_resolve_to_the_pinned_turbo_defaults() {
    let resolved = Requested::default().effective();
    assert_eq!(resolved.inference_steps, 8);
    assert_eq!(resolved.guidance_scale, 1.0);
    assert_eq!(resolved.shift, 3.0);
    assert_eq!(resolved.lm_cfg_scale, 2.0);
    assert_eq!(resolved.lm_temperature, 0.85);
    assert!(!resolved.use_cot_caption);
    assert_eq!(effective_steps(None), 8);
    assert_eq!(effective_steps(Some(0)), 8);
    assert_eq!(effective_steps(Some(12)), 12);
    assert_eq!(effective_steps(Some(201)), 200);
    assert_eq!(defaults().peak_clip, 0);
    assert_eq!(defaults().output_format, "wav16");
    assert!(lm_applies(None));
    assert!(!lm_applies(Some("cover")));
    assert!(!guidance_oversaturates_turbo(1.0));
    assert!(guidance_oversaturates_turbo(1.5));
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
        "ace_xl_turbo_invalid_steps"
    );
    assert_eq!(
        Requested {
            guidance_scale: Some(16.0),
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "ace_xl_turbo_invalid_guidance"
    );
    assert_eq!(
        Requested {
            shift: Some(6.0),
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "ace_xl_turbo_invalid_shift"
    );
}

#[test]
fn persist_and_runner_payload_keep_a_non_default_twelve_step_job() {
    let mut params = json!({
        "caption": "wide drums, late-night XL turbo",
        "lyrics": "[Verse]\nNight train",
        "duration": 30.0,
        "seed": 42,
        "inference_steps": 12,
        "guidance_scale": 0.8,
        "shift": 2.0,
        "lm_temperature": 0.65,
        "lm_cfg_scale": 2.5,
        "use_cot_caption": false,
        "model_selection": {
            "provider": "ace-step",
            "synthesis": "acestep-v15-xl-turbo-Q8_0.gguf",
            "language": "acestep-5Hz-lm-0.6B-Q8_0.gguf"
        }
    });
    persist_effective(&mut params);
    assert_eq!(params["inference_steps"], 12);
    assert_eq!(params["guidance_scale"], 0.8);
    assert_eq!(params["shift"], 2.0);
    let payload = runner_payload(
        &params,
        "acestep-5Hz-lm-0.6B-Q8_0.gguf",
        "acestep-v15-xl-turbo-Q8_0.gguf",
    )
    .unwrap();
    assert_eq!(payload["inference_steps"], 12);
    assert_eq!(payload["guidance_scale"], 0.8);
    assert_eq!(payload["shift"], 2.0);
    assert_eq!(payload["lm_cfg_scale"], 2.5);
    assert_eq!(payload["lm_temperature"], 0.65);
    assert_eq!(payload["use_cot_caption"], false);
    assert_eq!(payload["peak_clip"], 0);
    assert_eq!(payload["output_format"], "wav16");
    assert_eq!(payload["synth_model"], "acestep-v15-xl-turbo-Q8_0.gguf");
    assert_eq!(payload["lm_mode"], "generate");
    assert_eq!(
        runner_payload(&params, "lm.gguf", "acestep-v15-turbo-Q8_0.gguf").unwrap_err(),
        "ace_xl_turbo_unknown_weights"
    );
}

#[tokio::test]
async fn editor_non_default_steps_reach_the_pinned_ace_server_transport() {
    let captured = Arc::new(Mutex::new(Vec::<(String, Value)>::new()));
    let seen = captured.clone();
    let lm_result = json!({
        "caption": "wide drums, late-night XL turbo",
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
                        assert_eq!(request["guidance_scale"], 0.8);
                        assert_eq!(request["shift"], 2.0);
                        assert_eq!(request["lm_temperature"], 0.65);
                        assert_eq!(request["lm_cfg_scale"], 2.5);
                        assert_eq!(request["use_cot_caption"], false);
                        assert_eq!(request["synth_model"], "acestep-v15-xl-turbo-Q8_0.gguf");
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
                        assert_eq!(request["guidance_scale"], 0.8);
                        assert_eq!(request["shift"], 2.0);
                        assert_eq!(request["synth_model"], "acestep-v15-xl-turbo-Q8_0.gguf");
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
        "caption": "wide drums, late-night XL turbo",
        "lyrics": "[Verse]\nNight train",
        "duration": 30.0,
        "seed": 42,
        "inference_steps": 12,
        "guidance_scale": 0.8,
        "shift": 2.0,
        "lm_temperature": 0.65,
        "lm_cfg_scale": 2.5,
        "use_cot_caption": false,
        "model_selection": {
            "provider": "ace-step",
            "synthesis": "acestep-v15-xl-turbo-Q8_0.gguf",
            "language": "acestep-5Hz-lm-0.6B-Q8_0.gguf"
        }
    });
    let (audio, extension, meta) = client
        .generate(
            &params,
            "acestep-5Hz-lm-0.6B-Q8_0.gguf",
            "acestep-v15-xl-turbo-Q8_0.gguf",
            &CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap();
    server.abort();
    assert_eq!(audio, wav::tone(30.0));
    assert_eq!(extension, "wav");
    assert_eq!(meta["inference_steps"], 12);
    assert_eq!(meta["shift"], 2.0);
    assert_eq!(meta["guidance_scale"], 0.8);
    let calls = captured.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].0, "lm");
    assert_eq!(calls[1].0, "synth");
    assert_eq!(calls[0].1["inference_steps"], 12);
    assert_eq!(calls[1].1["inference_steps"], 12);
    assert_eq!(calls[1].1["guidance_scale"], 0.8);
    assert_eq!(calls[1].1["shift"], 2.0);
}
