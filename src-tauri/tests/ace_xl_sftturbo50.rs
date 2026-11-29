//! XL-SFTTURBO50 settings, defaults and a non-default ace-server transport regression (#277).
#[path = "../src/ace_xl_sftturbo50.rs"]
mod ace_xl_sftturbo50;

use ace_xl_sftturbo50::{
    defaults, effective_steps, lm_applies, matches, non_default_regression, persist_effective,
    precision, remix_payload, runner_payload, Requested, CATALOG_RECOMMENDED_STEPS, ENGINE_LABEL,
    ENGINE_SOURCE_REVISION, ENGINE_WINDOWS_SOURCE_REVISION, FAMILY, FILES, IS_TURBO, MAX_DURATION,
    MAX_EXTENDED_DURATION, MIN_DURATION, NON_DEFAULT_INFERENCE_STEPS, PRECISIONS, PROVIDER,
    UI_LM_TEMPERATURE_MAX, UI_LM_TEMPERATURE_MIN, WEIGHTS_REVISION,
};
use axum::{
    extract::Query,
    http::header::CONTENT_TYPE,
    routing::{get, post},
    Json, Router,
};
use music_generator::{
    catalog::{self, Selection},
    db::Database,
    engine::client::EngineClient,
    generation_limits::{self, validate_request},
    synthesis_policy::{self, Backend},
    types::GenerateRequest,
};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio_util::sync::CancellationToken;

#[path = "support/wav.rs"]
mod wav;

fn selection(synthesis: &str) -> Selection {
    Selection {
        provider: "ace-step".into(),
        synthesis: synthesis.into(),
        language: "acestep-5Hz-lm-0.6B-Q8_0.gguf".into(),
    }
}

fn job_params() -> Value {
    json!({
        "caption": "brushed drums, late-night trio",
        "lyrics": "[Verse]\nNight train",
        "duration": 30.0,
        "seed": 42,
        "inference_steps": NON_DEFAULT_INFERENCE_STEPS,
        "guidance_scale": 1.4,
        "shift": 2.5,
        "lm_temperature": 0.65,
        "lm_cfg_scale": 2.5,
        "use_cot_caption": false,
        "model_selection": {
            "provider": "ace-step",
            "synthesis": "acestep-v15-xl-sftturbo50-Q8_0.gguf",
            "language": "acestep-5Hz-lm-0.6B-Q8_0.gguf"
        }
    })
}

#[test]
fn family_covers_all_published_xl_precisions_and_not_standard_sftturbo50() {
    assert_eq!(FAMILY, "acestep-v15-xl-sftturbo50");
    assert_eq!(PROVIDER, "ace-step");
    assert!(IS_TURBO);
    assert_eq!(CATALOG_RECOMMENDED_STEPS, 8);
    assert_eq!(ENGINE_LABEL, "b7ba6d9-sandbox2-steps200");
    assert_eq!(
        ENGINE_SOURCE_REVISION,
        "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253"
    );
    assert_eq!(
        ENGINE_WINDOWS_SOURCE_REVISION,
        "6013134c136d9fb4e970cf690e76925be9553da0"
    );
    assert_eq!(MIN_DURATION, 10.0);
    assert_eq!(MAX_DURATION, 600.0);
    assert_eq!(MAX_EXTENDED_DURATION, 900.0);
    assert_eq!(UI_LM_TEMPERATURE_MIN, 0.3);
    assert_eq!(UI_LM_TEMPERATURE_MAX, 1.5);
    assert_eq!(PRECISIONS, ["BF16", "Q4_K_M", "Q5_K_M", "Q6_K", "Q8_0"]);
    assert_eq!(FILES.len(), PRECISIONS.len());
    let catalog = catalog::catalog();
    assert_eq!(catalog.revision, WEIGHTS_REVISION);
    assert!(catalog
        .expert_families
        .iter()
        .any(|family| family == "acestep-v15-xl-sftturbo50"));
    for file in FILES {
        assert!(matches(file), "{file}");
        assert!(matches(&format!("/Users/me/models/{file}")));
        let quant = precision(file).unwrap();
        assert!(PRECISIONS.contains(&quant));
        let model = catalog
            .models
            .iter()
            .find(|model| model.file == *file)
            .unwrap();
        assert_eq!(model.provider, "ace-step");
        assert_eq!(model.role, "synthesis");
        assert_eq!(model.family, "acestep-v15-xl-sftturbo50");
        assert_eq!(model.precision, quant);
        assert_eq!(model.recommended_steps, Some(8));
        catalog.required(&selection(file)).unwrap();
    }
    assert!(!matches("acestep-v15-sftturbo50-Q8_0.gguf"));
    assert!(!matches("acestep-v15-xl-turbo-Q8_0.gguf"));
    assert!(!matches("acestep-v15-xl-sft-Q8_0.gguf"));
}

#[test]
fn missing_and_zero_requests_resolve_to_the_pinned_turbo_merge_defaults() {
    let resolved = Requested::default().effective();
    assert_eq!(resolved.inference_steps, 8);
    assert_eq!(resolved.guidance_scale, 1.0);
    assert_eq!(resolved.shift, 3.0);
    assert_eq!(resolved.lm_cfg_scale, 2.0);
    assert_eq!(resolved.lm_temperature, 0.85);
    assert!(resolved.use_cot_caption);
    assert_eq!(effective_steps(None), 8);
    assert_eq!(effective_steps(Some(0)), 8);
    assert_eq!(effective_steps(Some(50)), 50);
    assert_eq!(effective_steps(Some(201)), 200);
    assert_eq!(defaults().peak_clip, 0);
    assert_eq!(defaults().output_format, "wav16");
    assert!(lm_applies(None));
    assert!(!lm_applies(Some("cover")));
    assert!(!lm_applies(Some("cover-nofsq")));
    assert!(!lm_applies(Some("lego")));
    assert_eq!(
        generation_limits::effective_steps(None, "acestep-v15-xl-sftturbo50-Q8_0.gguf"),
        8
    );
    assert_eq!(
        generation_limits::effective_steps(Some(0), "acestep-v15-xl-sftturbo50-BF16.gguf"),
        8
    );
}

#[test]
fn gpu_and_cpu_session_recommendations_stay_at_eight_turbo_steps() {
    let selection = selection("acestep-v15-xl-sftturbo50-Q8_0.gguf");
    let gpu = synthesis_policy::policy(Backend::Gpu, &selection);
    let cpu = synthesis_policy::policy(Backend::Cpu, &selection);
    assert_eq!(gpu.recommended_steps, 8);
    assert_eq!(gpu.legacy_inference_steps, 8);
    assert_eq!(gpu.defaults.inference_steps, 8);
    assert_eq!(cpu.recommended_steps, 8);
    assert_eq!(cpu.legacy_inference_steps, 8);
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
        "ace_xl_sftturbo50_invalid_steps"
    );
    assert_eq!(
        Requested {
            guidance_scale: Some(16.0),
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "ace_xl_sftturbo50_invalid_guidance"
    );
    assert_eq!(
        Requested {
            shift: Some(6.0),
            ..Requested::default()
        }
        .validate()
        .unwrap_err(),
        "ace_xl_sftturbo50_invalid_shift"
    );
}

#[test]
fn persist_and_runner_payload_keep_a_non_default_fifty_step_job() {
    let mut params = job_params();
    persist_effective(&mut params);
    assert_eq!(params["inference_steps"], 50);
    assert_eq!(params["guidance_scale"], 1.4);
    assert_eq!(params["shift"], 2.5);
    let payload = runner_payload(
        &params,
        "acestep-5Hz-lm-0.6B-Q8_0.gguf",
        "acestep-v15-xl-sftturbo50-Q8_0.gguf",
    )
    .unwrap();
    assert_eq!(payload["inference_steps"], 50);
    assert_eq!(payload["guidance_scale"], 1.4);
    assert_eq!(payload["shift"], 2.5);
    assert_eq!(payload["lm_cfg_scale"], 2.5);
    assert_eq!(payload["lm_temperature"], 0.65);
    assert_eq!(payload["use_cot_caption"], false);
    assert_eq!(payload["peak_clip"], 0);
    assert_eq!(payload["output_format"], "wav16");
    assert_eq!(
        payload["synth_model"],
        "acestep-v15-xl-sftturbo50-Q8_0.gguf"
    );
    assert_eq!(payload["lm_model"], "acestep-5Hz-lm-0.6B-Q8_0.gguf");
    assert_eq!(
        runner_payload(&params, "lm.gguf", "acestep-v15-sftturbo50-Q8_0.gguf").unwrap_err(),
        "ace_xl_sftturbo50_unknown_weights"
    );
    let remix = remix_payload(&params, "acestep-v15-xl-sftturbo50-Q5_K_M.gguf", false).unwrap();
    assert_eq!(remix["task_type"], "cover");
    assert_eq!(remix["inference_steps"], 50);
    assert_eq!(remix["shift"], 2.5);
    assert!(remix.get("lm_model").is_none());
    assert!(remix.get("lm_cfg_scale").is_none());
}

#[test]
fn queued_jobs_store_legacy_eight_and_explicit_fifty_steps() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let model = selection("acestep-v15-xl-sftturbo50-Q8_0.gguf");
    let caps = catalog::capabilities(&model).unwrap();
    let mut automatic = GenerateRequest {
        model_selection: Some(model.clone()),
        prompt: "quiet piano".into(),
        duration: 30.0,
        ..Default::default()
    };
    assert_eq!(validate_request(&automatic, &caps).unwrap(), 30.0);
    let auto_id = db.enqueue(&automatic).unwrap().remove(0);
    assert_eq!(db.song(&auto_id).unwrap().params["inference_steps"], 8);
    automatic.inference_steps = 50;
    automatic.lm_temperature = Some(0.65);
    let fifty_id = db.enqueue(&automatic).unwrap().remove(0);
    let stored = db.song(&fifty_id).unwrap().params;
    assert_eq!(stored["inference_steps"], 50);
    assert_eq!(stored["lm_temperature"], 0.65);
    assert_eq!(
        stored["model_selection"]["synthesis"],
        "acestep-v15-xl-sftturbo50-Q8_0.gguf"
    );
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
                        assert_eq!(request["inference_steps"], 50);
                        assert_eq!(request["guidance_scale"], 1.4);
                        assert_eq!(request["shift"], 2.5);
                        assert_eq!(request["lm_temperature"], 0.65);
                        assert_eq!(request["lm_cfg_scale"], 2.5);
                        assert_eq!(request["use_cot_caption"], false);
                        assert_eq!(
                            request["synth_model"],
                            "acestep-v15-xl-sftturbo50-Q8_0.gguf"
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
                        assert_eq!(request["inference_steps"], 50);
                        assert_eq!(request["guidance_scale"], 1.4);
                        assert_eq!(request["shift"], 2.5);
                        assert_eq!(
                            request["synth_model"],
                            "acestep-v15-xl-sftturbo50-Q8_0.gguf"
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
    let params = job_params();
    let (audio, extension, meta) = client
        .generate(
            &params,
            "acestep-5Hz-lm-0.6B-Q8_0.gguf",
            "acestep-v15-xl-sftturbo50-Q8_0.gguf",
            &CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap();
    server.abort();
    assert_eq!(audio, wav::tone(30.0));
    assert_eq!(extension, "wav");
    assert_eq!(meta["inference_steps"], 50);
    let calls = captured.lock().unwrap();
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].0, "lm");
    assert_eq!(calls[1].0, "synth");
    assert_eq!(calls[0].1["inference_steps"], 50);
    assert_eq!(calls[1].1["inference_steps"], 50);
    assert_eq!(calls[1].1["guidance_scale"], 1.4);
    assert_eq!(calls[1].1["shift"], 2.5);
    assert_eq!(params["inference_steps"], 50);
}
