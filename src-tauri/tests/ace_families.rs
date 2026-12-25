//! Every published ACE-Step family through the real queue and ace-server transport.
use axum::{
    extract::{Query, State},
    http::header::CONTENT_TYPE,
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use music_generator::{
    catalog::{self, Selection},
    db::Database,
    engine::{ace::AceOptions, client::EngineClient},
    synthesis_policy::{policy, Backend},
    types::GenerateRequest,
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeSet, HashMap},
    sync::{Arc, Mutex},
};
use tokio_util::sync::CancellationToken;

#[path = "support/wav.rs"]
mod wav;

const LANGUAGE: &str = "acestep-5Hz-lm-0.6B-Q8_0.gguf";
const CONTINUOUS: &str = "acestep-v15-turbo-continuous";

struct Family {
    name: &'static str,
    engine_steps: u32,
    recommended_steps: u32,
    engine_shift: Option<f64>,
}

const fn family(
    name: &'static str,
    engine_steps: u32,
    recommended_steps: u32,
    engine_shift: Option<f64>,
) -> Family {
    Family {
        name,
        engine_steps,
        recommended_steps,
        engine_shift,
    }
}

const FAMILIES: &[Family] = &[
    family("acestep-v15-base", 50, 80, Some(1.0)),
    family("acestep-v15-sft", 50, 80, Some(1.0)),
    family("acestep-v15-sftturbo50", 8, 8, Some(3.0)),
    family("acestep-v15-turbo", 8, 8, Some(3.0)),
    family(CONTINUOUS, 8, 8, None),
    family("acestep-v15-turbo-shift1", 8, 8, Some(3.0)),
    family("acestep-v15-turbo-shift3", 8, 8, Some(3.0)),
    family("acestep-v15-xl-base", 50, 80, Some(1.0)),
    family("acestep-v15-xl-sft", 50, 80, Some(1.0)),
    family("acestep-v15-xl-sftturbo50", 8, 8, Some(3.0)),
    family("acestep-v15-xl-turbo", 8, 8, Some(3.0)),
];

fn request(family: &str, options: AceOptions) -> GenerateRequest {
    let mut request = GenerateRequest {
        model_selection: Some(Selection {
            provider: "ace-step".into(),
            synthesis: format!("{family}-Q8_0.gguf"),
            language: LANGUAGE.into(),
        }),
        prompt: "quiet piano".into(),
        duration: 10.0,
        seed: 42,
        ..Default::default()
    };
    request.inference_options.ace = Some(options);
    request
}

/// Return the parameters the worker receives for a newly queued request.
fn queue(db: &Database, request: &GenerateRequest) -> Value {
    let id = db.enqueue(request).unwrap().remove(0);
    let (claimed, params) = db.claim_next().unwrap().unwrap();
    assert_eq!(claimed, id);
    db.fail(&id, "fixture").unwrap();
    params
}

#[test]
fn the_table_covers_every_published_family() {
    let published: BTreeSet<_> = catalog::catalog()
        .models
        .iter()
        .filter(|model| model.provider == "ace-step" && model.role == "synthesis")
        .map(|model| model.file.rsplit_once('-').unwrap().0.to_owned())
        .collect();
    let expected = FAMILIES
        .iter()
        .map(|family| family.name.to_owned())
        .collect();
    assert_eq!(published, expected);
}

#[test]
fn omitted_options_are_stored_with_the_engine_defaults_of_the_family() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    for family in FAMILIES {
        let params = queue(&db, &request(family.name, AceOptions::default()));
        assert_eq!(
            params["inference_steps"], family.engine_steps,
            "{}",
            family.name
        );
        assert_eq!(
            params["ace"]["shift"].as_f64(),
            family.engine_shift,
            "{}",
            family.name
        );
        assert_eq!(params["ace"]["lm_cfg_scale"], 2.0, "{}", family.name);
    }
}

#[test]
fn recommended_steps_follow_the_family_and_stay_low_on_the_cpu() {
    for family in FAMILIES {
        let selection = request(family.name, AceOptions::default())
            .model_selection
            .unwrap();
        let steps = |backend| policy(backend, &selection).recommended_steps;
        assert_eq!(
            steps(Backend::Gpu),
            family.recommended_steps,
            "{}",
            family.name
        );
        assert_eq!(
            steps(Backend::Cpu),
            family.recommended_steps.min(30),
            "{}",
            family.name
        );
    }
}

#[test]
fn turbo_continuous_rejects_a_shift_and_takes_its_steps_from_a_custom_schedule() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let shifted = AceOptions {
        shift: Some(2.0),
        ..Default::default()
    };
    assert!(db.enqueue(&request(CONTINUOUS, shifted)).is_err());
    let scheduled = AceOptions {
        custom_timesteps: Some("1,0.75,0.5,0.25,0".into()),
        ..Default::default()
    };
    let params = queue(&db, &request(CONTINUOUS, scheduled));
    assert_eq!(params["inference_steps"], 4);
    assert!(params["ace"].get("shift").is_none());
}

type Calls = Arc<Mutex<Vec<Value>>>;

async fn accept(id: &'static str, calls: Calls, request: Value) -> Json<Value> {
    calls.lock().unwrap().push(request);
    Json(json!({ "id": id }))
}

async fn job(Query(query): Query<HashMap<String, String>>) -> Response {
    if !query.contains_key("result") {
        return Json(json!({"status": "done"})).into_response();
    }
    if query["id"] == "synth" {
        return ([(CONTENT_TYPE, "audio/wav")], wav::tone(10.0)).into_response();
    }
    // The language model echoes its own render settings. They must not win over the job.
    Json(json!({
        "caption": "model text",
        "duration": 10,
        "audio_codes": vec!["7"; 50].join(","),
        "inference_steps": 99,
        "guidance_scale": 9.9,
        "shift": 9.0,
    }))
    .into_response()
}

/// Start an ace-server stand-in that records the language model and synthesis requests.
async fn serve(calls: Calls) -> (String, tokio::task::JoinHandle<()>) {
    let app = Router::new()
        .route(
            "/lm",
            post(|State(calls), Json(request)| accept("lm", calls, request)),
        )
        .route(
            "/synth",
            post(|State(calls), Json(request)| accept("synth", calls, request)),
        )
        .route("/job", get(job))
        .with_state(calls);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (url, server)
}

#[tokio::test]
async fn chosen_options_reach_the_language_model_and_synthesis_of_every_family() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let calls = Calls::default();
    let (url, server) = serve(calls.clone()).await;
    let client = EngineClient::new(url.clone(), url, 0.01, 1.0).unwrap();
    for family in FAMILIES {
        let shift = family.engine_shift.map(|_| 2.5);
        let mut request = request(
            family.name,
            AceOptions {
                guidance_scale: Some(1.5),
                shift,
                lm_cfg_scale: Some(3.0),
                ..Default::default()
            },
        );
        request.inference_steps = 12;
        request.lm_temperature = Some(0.65);
        let params = queue(&db, &request);
        let synthesis = &request.model_selection.as_ref().unwrap().synthesis;
        let (_, _, meta) = client
            .generate(
                &params,
                LANGUAGE,
                synthesis,
                &CancellationToken::new(),
                |_| {},
            )
            .await
            .unwrap();
        assert_eq!(meta["inference_steps"], 12, "{synthesis}");

        let calls = std::mem::take(&mut *calls.lock().unwrap());
        assert_eq!(calls.len(), 2, "{synthesis}");
        for call in &calls {
            assert_eq!(call["synth_model"], *synthesis);
            assert_eq!(call["inference_steps"], 12, "{synthesis}");
            assert_eq!(call["guidance_scale"], 1.5, "{synthesis}");
        }
        assert_eq!(calls[0]["shift"].as_f64(), shift, "{synthesis}");
        assert_eq!(calls[0]["lm_cfg_scale"], 3.0, "{synthesis}");
        assert_eq!(calls[0]["lm_temperature"], 0.65, "{synthesis}");
        if shift.is_some() {
            assert_eq!(calls[1]["shift"].as_f64(), shift, "{synthesis}");
        }
    }
    server.abort();
}
