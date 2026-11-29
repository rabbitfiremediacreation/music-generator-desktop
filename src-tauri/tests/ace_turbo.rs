//! Standard TURBO settings, defaults and a non-default ace-server transport regression (#271).
use axum::{
    extract::Query,
    http::header::CONTENT_TYPE,
    routing::{get, post},
    Json, Router,
};
use music_generator::{
    catalog::{self, Selection},
    db::Database,
    engine::{
        ace_turbo::{
            apply_runner_fields, matches_synthesis, persist_effective, runner_payload,
            turbo_profile, CATALOG_REVISION, FAMILY, PRECISIONS, SOURCE_REVISION,
        },
        client::EngineClient,
    },
    generation_limits::validate_request,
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

const NON_DEFAULT_STEPS: u32 = 12;
const SYNTH: &str = "acestep-v15-turbo-Q8_0.gguf";
const LM: &str = "acestep-5Hz-lm-0.6B-Q8_0.gguf";

fn selection() -> Selection {
    Selection {
        provider: "ace-step".into(),
        synthesis: SYNTH.into(),
        language: LM.into(),
    }
}

fn job_params() -> Value {
    json!({
        "caption": "brushed drums, late-night trio",
        "lyrics": "[Verse]\nNight train",
        "duration": 30.0,
        "seed": 42,
        "inference_steps": NON_DEFAULT_STEPS,
        "guidance_scale": 1.4,
        "shift": 2.5,
        "lm_temperature": 0.65,
        "lm_cfg_scale": 2.5,
        "use_cot_caption": false,
        "model_selection": {
            "provider": "ace-step",
            "synthesis": SYNTH,
            "language": LM
        }
    })
}

#[test]
fn family_covers_all_published_turbo_precisions_and_not_shift_or_continuous() {
    let catalog = catalog::catalog();
    assert!(catalog
        .expert_families
        .iter()
        .any(|family| family == FAMILY));
    let profile = turbo_profile();
    assert!(profile.turbo);
    assert_eq!(profile.engine_auto_steps, 8);
    assert_eq!(profile.engine_auto_shift, 3.0);
    assert_eq!(profile.engine_auto_guidance, 1.0);
    assert_eq!(SOURCE_REVISION, "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253");
    assert_eq!(CATALOG_REVISION, "666ac70204440867d8c01ba4b119cc79c95b370a");
    for precision in PRECISIONS {
        let file = format!("acestep-v15-turbo-{precision}.gguf");
        assert!(matches_synthesis(&file), "{file}");
        assert!(catalog.models.iter().any(|model| model.file == file
            && model.family == FAMILY
            && model.recommended_steps == Some(8)));
    }
    for other in [
        "acestep-v15-turbo-continuous-Q8_0.gguf",
        "acestep-v15-turbo-shift1-Q8_0.gguf",
        "acestep-v15-turbo-shift3-Q6_K.gguf",
        "acestep-v15-xl-turbo-Q8_0.gguf",
    ] {
        assert!(!matches_synthesis(other), "{other}");
    }
}

#[test]
fn persist_and_runner_payload_keep_a_non_default_twelve_step_job() {
    let mut params = job_params();
    persist_effective(&mut params).unwrap();
    assert_eq!(params["inference_steps"], 12);
    assert_eq!(params["guidance_scale"], 1.4);
    assert_eq!(params["shift"], 2.5);
    assert_eq!(params["ace"]["shift"], 2.5);
    let payload = runner_payload(&params, LM, SYNTH).unwrap();
    assert_eq!(payload["inference_steps"], 12);
    assert_eq!(payload["guidance_scale"], 1.4);
    assert_eq!(payload["shift"], 2.5);
    assert_eq!(payload["lm_cfg_scale"], 2.5);
    assert_eq!(payload["synth_model"], SYNTH);
    assert!(runner_payload(&params, LM, "acestep-v15-turbo-shift3-Q8_0.gguf").is_err());
}

#[test]
fn queued_jobs_store_legacy_eight_and_explicit_twelve_steps() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let model = selection();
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
    automatic.inference_steps = NON_DEFAULT_STEPS;
    automatic.lm_temperature = Some(0.65);
    let stored = db
        .song(&db.enqueue(&automatic).unwrap().remove(0))
        .unwrap()
        .params;
    assert_eq!(stored["inference_steps"], 12);
    assert_eq!(stored["lm_temperature"], 0.65);
}

#[tokio::test]
async fn editor_non_default_shift_and_steps_reach_the_pinned_ace_server_transport() {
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
                        assert_eq!(request["guidance_scale"], 1.4);
                        assert_eq!(request["shift"], 2.5);
                        assert_eq!(request["lm_cfg_scale"], 2.5);
                        assert_eq!(request["synth_model"], SYNTH);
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
                        assert_eq!(request["guidance_scale"], 1.4);
                        assert_eq!(request["shift"], 2.5);
                        assert_eq!(request["synth_model"], SYNTH);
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
    let mut params = job_params();
    apply_runner_fields(&mut params, &job_params()).unwrap();
    let (audio, extension, meta) = client
        .generate(&params, LM, SYNTH, &CancellationToken::new(), |_| {})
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
    assert_eq!(calls[0].1["shift"], 2.5);
    assert_eq!(calls[1].1["shift"], 2.5);
    assert_eq!(calls[1].1["inference_steps"], 12);
}
