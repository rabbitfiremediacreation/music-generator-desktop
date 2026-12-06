//! ACE-Step 1.5 SFT (#269): catalog inventory, variant defaults, and a
//! non-default runner-boundary regression. Shared transport stays with #268.

use axum::{
    extract::Query,
    http::header::CONTENT_TYPE,
    routing::{get, post},
    Json, Router,
};
use music_generator::engine::ace_sft::{self, FAMILY, FILES, PROVIDER, WEIGHTS};
use music_generator::engine::client::EngineClient;
use serde_json::{json, Value};
use std::{collections::HashMap, path::PathBuf, process::Command};
use tokio_util::sync::CancellationToken;

#[path = "support/wav.rs"]
mod wav;

const SFT: &str = "acestep-v15-sft-Q8_0.gguf";
const LM: &str = "acestep-5Hz-lm-0.6B-Q8_0.gguf";

fn catalog() -> Value {
    serde_json::from_str(include_str!("../../models/catalog.json")).unwrap()
}

fn engine_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/engine/ace-server")
}

fn probe_steps(requested: u32) -> u32 {
    let engine = engine_bin();
    let output = Command::new(&engine)
        .current_dir(engine.parent().unwrap())
        .args(["--desktop-iteration-probe", &requested.to_string()])
        .output()
        .expect("pinned ace-server");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .last()
        .unwrap()
        .parse()
        .unwrap()
}

fn sft_params() -> Value {
    json!({
        "caption": "A lighthouse in the rain",
        "style": "quiet piano",
        "lyrics": "[Instrumental]",
        "duration": 10.0,
        "seed": 42,
        "inference_steps": 80,
        "lm_temperature": 1.1,
        "use_cot_caption": false,
        "model_selection": {
            "provider": "ace-step",
            "synthesis": SFT,
            "language": LM
        },
        "ace": {
            "guidance_scale": 1.5,
            "shift": 1.0,
            "lm_cfg_scale": 3.0
        }
    })
}

#[test]
fn every_sft_precision_is_inventoried_and_shares_the_catalog_step_default() {
    let catalog = catalog();
    let models = catalog["models"].as_array().unwrap();
    let mut seen = Vec::new();
    for model in models {
        if model["family"] != FAMILY {
            continue;
        }
        assert_eq!(model["provider"], PROVIDER);
        assert_eq!(model["role"], "synthesis");
        assert_eq!(
            model["recommended_steps"],
            ace_sft::CATALOG_RECOMMENDED_STEPS
        );
        let file = model["file"].as_str().unwrap();
        assert!(ace_sft::matches(file), "{file}");
        let weight =
            ace_sft::weight_for(file).unwrap_or_else(|| panic!("uninventoried SFT file {file}"));
        assert_eq!(weight.precision, model["precision"]);
        assert_eq!(weight.sha256, model["sha256"]);
        assert_eq!(
            weight.estimated_bytes,
            model["estimated_bytes"].as_u64().unwrap()
        );
        seen.push(file.to_string());
    }
    assert_eq!(seen.len(), WEIGHTS.len(), "catalog SFT files: {seen:?}");
    assert_eq!(FILES.len(), WEIGHTS.len());
    for other in [
        "acestep-v15-base-Q8_0.gguf",
        "acestep-v15-sftturbo50-Q8_0.gguf",
        "acestep-v15-xl-sft-Q8_0.gguf",
        "acestep-v15-turbo-Q8_0.gguf",
    ] {
        assert!(!ace_sft::matches(other), "{other}");
    }
}

#[test]
fn sft_autos_are_not_turbo_and_catalog_gpu_default_is_not_the_engine_auto() {
    assert_eq!(
        music_generator::generation_limits::effective_steps(None, SFT),
        50
    );
    assert_eq!(
        music_generator::generation_limits::effective_steps(Some(0), SFT),
        50
    );
    assert_eq!(
        music_generator::generation_limits::effective_steps(Some(80), SFT),
        80
    );
    assert_eq!(
        music_generator::generation_limits::effective_steps(Some(201), SFT),
        200
    );
    assert_eq!(ace_sft::recommended_steps("gpu"), 80);
    assert_eq!(ace_sft::recommended_steps("cpu"), 30);
    assert_ne!(
        ace_sft::CATALOG_RECOMMENDED_STEPS,
        ace_sft::ENGINE_AUTO_STEPS
    );
    let defaults = ace_sft::model_defaults();
    assert_eq!(defaults["inference_steps"], 80);
    assert_eq!(defaults["guidance_scale"], 1.0);
    assert_eq!(defaults["shift"], 1.0);
    assert_eq!(defaults["lm_cfg_scale"], 2.0);
    assert_eq!(defaults["use_cot_caption"], false);
    let legacy = ace_sft::legacy_runner_values(&json!({}), SFT);
    assert_eq!(legacy["inference_steps"], 50);
    assert_eq!(legacy["guidance_scale"], 1.0);
}

#[test]
#[ignore = "requires a locally prepared ace-server; bundle CI probes the packaged runner separately"]
fn pinned_sft_runner_maps_the_catalog_non_default_to_eighty_steps() {
    assert!(engine_bin().is_file(), "pinned ace-server is missing");
    assert_eq!(probe_steps(0), ace_sft::ENGINE_AUTO_STEPS);
    assert_eq!(probe_steps(80), ace_sft::CATALOG_RECOMMENDED_STEPS);
    assert_eq!(probe_steps(200), 200);
    assert_eq!(probe_steps(201), 200);
}

#[tokio::test]
async fn non_default_sft_steps_and_guidance_reach_the_actual_lm_and_synth_requests() {
    let mut params = sft_params();
    ace_sft::apply_model_defaults(&mut params);
    ace_sft::validate(&params).unwrap();
    let expected = ace_sft::legacy_runner_values(&params, SFT);
    assert_eq!(expected["inference_steps"], 80);
    assert_eq!(expected["guidance_scale"], 1.5);
    assert_eq!(expected["shift"], 1.0);
    assert_eq!(expected["lm_cfg_scale"], 3.0);
    assert_eq!(expected["lm_temperature"], 1.1);

    let app = Router::new()
        .route(
            "/lm",
            post(|Json(request): Json<Value>| async move {
                assert_eq!(request["inference_steps"], 80);
                assert_eq!(request["guidance_scale"], 1.5);
                assert_eq!(request["shift"], 1.0);
                assert_eq!(request["lm_cfg_scale"], 3.0);
                assert_eq!(request["lm_temperature"], 1.1);
                assert_eq!(request["use_cot_caption"], false);
                assert_eq!(request["synth_model"], SFT);
                Json(json!({"id": "lm"}))
            }),
        )
        .route(
            "/synth",
            post(|Json(request): Json<Value>| async move {
                assert_eq!(request["inference_steps"], 80);
                assert_eq!(request["guidance_scale"], 1.5);
                assert_eq!(request["shift"], 1.0);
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
                                "duration": 10.0,
                                "audio_codes": vec!["7"; 50].join(","),
                                "inference_steps": 8,
                                "guidance_scale": 9.9
                            }))
                            .unwrap(),
                        )
                    } else {
                        ([(CONTENT_TYPE, "audio/wav")], wav::tone(10.0))
                    }
                },
            ),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let client = EngineClient::new(base.clone(), base, 0.01, 1.0).unwrap();
    let (audio, extension, meta) = client
        .generate(&params, LM, SFT, &CancellationToken::new(), |_| {})
        .await
        .unwrap();
    server.abort();
    assert_eq!(audio, wav::tone(10.0));
    assert_eq!(extension, "wav");
    assert_eq!(meta["inference_steps"], 80);
    assert_eq!(meta["guidance_scale"], 1.5);
    assert_eq!(meta["shift"], 1.0);
    assert_eq!(params["ace"]["guidance_scale"], 1.5);
}
