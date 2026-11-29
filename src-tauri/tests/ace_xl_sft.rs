//! ACE-Step 1.5 XL-SFT (#276): inventory, variant defaults, and a non-default
//! runner-boundary regression. Shared transport stays with #268.

use axum::{
    extract::Query,
    http::header::CONTENT_TYPE,
    routing::{get, post},
    Json, Router,
};
use music_generator::{engine::client::EngineClient, types::GenerateRequest};
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    path::PathBuf,
    process::Command,
    sync::{Arc, Mutex},
};
use tokio_util::sync::CancellationToken;

#[path = "../src/ace_xl_sft.rs"]
mod ace_xl_sft;
#[path = "support/wav.rs"]
mod wav;

const XL_SFT: &str = "acestep-v15-xl-sft-Q8_0.gguf";
const LM: &str = "acestep-5Hz-lm-0.6B-Q8_0.gguf";

fn catalog() -> Value {
    serde_json::from_str(include_str!("../../models/catalog.json")).unwrap()
}

fn catalog_models() -> Vec<Value> {
    catalog()["models"].as_array().cloned().unwrap()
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

#[test]
fn every_xl_sft_precision_is_inventoried_and_shares_the_catalog_step_default() {
    let models = catalog_models();
    let mut seen = Vec::new();
    for model in &models {
        if model["family"] != ace_xl_sft::FAMILY {
            continue;
        }
        assert_eq!(model["provider"], ace_xl_sft::PROVIDER);
        assert_eq!(model["role"], "synthesis");
        assert_eq!(
            model["recommended_steps"],
            ace_xl_sft::CATALOG_RECOMMENDED_STEPS
        );
        let file = model["file"].as_str().unwrap();
        assert!(ace_xl_sft::is_xl_sft_synthesis(file), "{file}");
        let weight = ace_xl_sft::PRECISIONS
            .iter()
            .find(|weight| weight.file == file)
            .unwrap_or_else(|| panic!("uninventoried XL-SFT file {file}"));
        assert_eq!(weight.precision, model["precision"]);
        assert_eq!(weight.sha256, model["sha256"]);
        assert_eq!(weight.estimated_bytes, model["estimated_bytes"]);
        seen.push(file.to_string());
    }
    assert_eq!(
        seen.len(),
        ace_xl_sft::PRECISIONS.len(),
        "catalog XL-SFT files: {seen:?}"
    );
    for other in [
        "acestep-v15-sft-Q8_0.gguf",
        "acestep-v15-xl-base-Q8_0.gguf",
        "acestep-v15-xl-sftturbo50-Q8_0.gguf",
        "acestep-v15-xl-turbo-Q8_0.gguf",
        "acestep-v15-base-Q8_0.gguf",
    ] {
        assert!(!ace_xl_sft::is_xl_sft_synthesis(other), "{other}");
    }
}

#[test]
fn xl_sft_autos_are_not_turbo_and_catalog_gpu_default_is_not_the_engine_auto() {
    assert_eq!(
        ace_xl_sft::PINNED_RUNTIME_REVISION,
        "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253"
    );
    assert_eq!(ace_xl_sft::PINNED_RUNTIME_TAG, "b7ba6d9-sandbox2-steps200");
    assert_eq!(
        ace_xl_sft::PINNED_WINDOWS_RUNTIME_REVISION,
        "6013134c136d9fb4e970cf690e76925be9553da0"
    );
    assert_eq!(
        ace_xl_sft::CATALOG_WEIGHTS_REVISION,
        "666ac70204440867d8c01ba4b119cc79c95b370a"
    );
    assert!(ace_xl_sft::PINNED_RUNTIME_SOURCE.contains("acestep.cpp"));
    assert_eq!(ace_xl_sft::OPTIONAL_LM_FAMILIES.len(), 3);
    assert_eq!(ace_xl_sft::precision_for(XL_SFT), Some("Q8_0"));
    assert_eq!(
        ace_xl_sft::AceXlSftControls::cpu_defaults().inference_steps,
        30
    );
    assert_eq!(ace_xl_sft::MIN_DURATION, 10.0);
    assert_eq!(ace_xl_sft::MAX_DURATION, 600.0);
    assert_eq!(ace_xl_sft::MAX_EXTENDED_DURATION, 900.0);
    assert_eq!(ace_xl_sft::engine_steps(None), 50);
    assert_eq!(ace_xl_sft::engine_steps(Some(0)), 50);
    assert_eq!(ace_xl_sft::engine_steps(Some(80)), 80);
    assert_eq!(ace_xl_sft::engine_steps(Some(201)), 200);
    assert_eq!(ace_xl_sft::recommended_steps("gpu"), 80);
    assert_eq!(ace_xl_sft::recommended_steps("cpu"), 30);
    assert_ne!(
        ace_xl_sft::CATALOG_RECOMMENDED_STEPS,
        ace_xl_sft::ENGINE_AUTO_STEPS
    );
    let gpu = ace_xl_sft::AceXlSftControls::gpu_defaults();
    assert_eq!(gpu.inference_steps, 80);
    assert_eq!(gpu.guidance_scale, 1.0);
    assert_eq!(gpu.shift, 1.0);
    assert_eq!(gpu.lm_cfg_scale, 2.0);
    assert_eq!(gpu.lm_mode, "generate");
    assert!(!gpu.use_cot_caption);
    assert!(ace_xl_sft::lm_applies(None));
    assert!(!ace_xl_sft::lm_applies(Some("cover")));
    assert!(!ace_xl_sft::lm_applies(Some("lego")));
}

#[test]
fn old_jobs_restore_historical_engine_autos_instead_of_the_new_catalog_default() {
    let legacy = json!({
        "model_selection": {"provider": "ace-step", "synthesis": XL_SFT, "language": LM},
        "inference_steps": 50,
        "lm_temperature": null,
        "keep_caption": true
    });
    let restored = ace_xl_sft::restore(&legacy);
    assert_eq!(restored.inference_steps, 50);
    assert_eq!(restored.lm_temperature, 0.85);
    assert_eq!(restored.guidance_scale, 1.0);
    assert_eq!(restored.shift, 1.0);
    assert_eq!(restored.lm_cfg_scale, 2.0);
    assert!(!restored.use_cot_caption);
    let omitted = json!({"inference_steps": 0});
    assert_eq!(ace_xl_sft::restore(&omitted).inference_steps, 50);
}

#[test]
fn nested_ace_and_cfg_scale_restore_guidance_and_shift() {
    let params = json!({
        "inference_steps": 80,
        "cfg_scale": 1.8,
        "ace": { "shift": 2.5, "lm_cfg_scale": 3.0 }
    });
    let restored = ace_xl_sft::restore(&params);
    assert_eq!(restored.inference_steps, 80);
    assert_eq!(restored.guidance_scale, 1.8);
    assert_eq!(restored.shift, 2.5);
    assert_eq!(restored.lm_cfg_scale, 3.0);
}

#[test]
fn optional_lm_planning_caps_invented_lyrics_and_keeps_written_lyrics() {
    let mut controls = ace_xl_sft::AceXlSftControls::gpu_defaults();
    controls.lm_temperature = 1.2;
    controls.use_cot_caption = true;
    let invented = ace_xl_sft::effective(&controls, true).unwrap();
    assert_eq!(invented.lm_temperature, 0.85);
    assert!(invented.use_cot_caption);
    let written = ace_xl_sft::effective(&controls, false).unwrap();
    assert_eq!(written.lm_temperature, 1.2);
    assert!(ace_xl_sft::invents_lyrics(&json!({"lyrics": ""})));
    assert!(!ace_xl_sft::invents_lyrics(
        &json!({"lyrics": "", "instrumental": true})
    ));
    assert!(!ace_xl_sft::invents_lyrics(
        &json!({"lyrics": "[Verse]\nwords"})
    ));
}

#[test]
fn xl_sft_validation_rejects_out_of_range_and_unknown_solvers() {
    let mut controls = ace_xl_sft::AceXlSftControls::gpu_defaults();
    controls.inference_steps = 201;
    assert!(ace_xl_sft::validate(&controls).is_err());
    controls = ace_xl_sft::AceXlSftControls::gpu_defaults();
    controls.guidance_scale = 10.1;
    assert!(ace_xl_sft::validate(&controls).is_err());
    controls = ace_xl_sft::AceXlSftControls::gpu_defaults();
    controls.solver = "heun".into();
    assert!(ace_xl_sft::validate(&controls).is_err());
    controls = ace_xl_sft::AceXlSftControls::gpu_defaults();
    controls.lm_mode = "plan".into();
    assert!(ace_xl_sft::validate(&controls).is_err());
    controls = ace_xl_sft::AceXlSftControls::gpu_defaults();
    controls.lm_top_p = 0.0;
    assert!(ace_xl_sft::validate(&controls).is_err());
    assert!(ace_xl_sft::lm_request(&json!({}), "", XL_SFT).is_err());
    assert!(ace_xl_sft::lm_request(&json!({}), LM, "acestep-v15-sft-Q8_0.gguf").is_err());
    assert!(ace_xl_sft::lm_request(&json!({}), LM, "acestep-v15-xl-sftturbo50-Q8_0.gguf").is_err());
}

#[test]
fn switching_from_turbo_drops_turbo_only_defaults() {
    let mut turbo = ace_xl_sft::AceXlSftControls::gpu_defaults();
    turbo.inference_steps = 8;
    turbo.shift = 3.0;
    let next = ace_xl_sft::compatible_on_model_change("acestep-v15-xl-turbo-Q8_0.gguf", &turbo);
    assert_eq!(next.inference_steps, 80);
    assert_eq!(next.shift, 1.0);
    let kept = ace_xl_sft::compatible_on_model_change(XL_SFT, &turbo);
    assert_eq!(kept.inference_steps, 8);
    assert_eq!(kept.shift, 3.0);
}

#[test]
fn stored_job_resolves_autos_so_repeats_keep_the_same_effective_values() {
    let mut params = json!({
        "model_selection": {"provider": "ace-step", "synthesis": XL_SFT, "language": LM},
        "caption": "quiet piano",
        "lyrics": "",
        "instrumental": true
    });
    let mut controls = ace_xl_sft::AceXlSftControls::gpu_defaults();
    controls.inference_steps = 80;
    controls.guidance_scale = 0.0;
    controls.shift = 0.0;
    ace_xl_sft::store_on_job(&mut params, &controls, false).unwrap();
    assert_eq!(params["inference_steps"], 80);
    assert_eq!(params["guidance_scale"], 1.0);
    assert_eq!(params["shift"], 1.0);
    assert_eq!(params["use_cot_caption"], false);
    let restored = ace_xl_sft::restore(&params);
    assert_eq!(restored.inference_steps, 80);
    assert_eq!(restored.guidance_scale, 1.0);
}

#[test]
#[ignore = "requires a locally prepared ace-server; bundle CI probes the packaged runner separately"]
fn pinned_xl_sft_runner_maps_the_catalog_non_default_to_eighty_steps() {
    assert!(engine_bin().is_file(), "pinned ace-server is missing");
    assert_eq!(probe_steps(0), ace_xl_sft::ENGINE_AUTO_STEPS);
    assert_eq!(probe_steps(80), ace_xl_sft::CATALOG_RECOMMENDED_STEPS);
    assert_eq!(probe_steps(200), 200);
    assert_eq!(probe_steps(201), 200);
}

#[tokio::test]
async fn non_default_xl_sft_steps_guidance_shift_and_lm_planning_reach_lm_and_synth() {
    let controls = ace_xl_sft::non_default_regression();
    let mut params = serde_json::to_value(GenerateRequest {
        model_selection: Some(music_generator::catalog::Selection {
            provider: "ace-step".into(),
            synthesis: XL_SFT.into(),
            language: LM.into(),
        }),
        prompt: "A lighthouse in the rain".into(),
        style: "quiet piano".into(),
        caption: "quiet piano, A lighthouse in the rain".into(),
        duration: 10.0,
        seed: 42,
        inference_steps: 80,
        lm_temperature: Some(0.65),
        instrumental: true,
        lyrics: "[Instrumental]".into(),
        keep_caption: false,
        ..Default::default()
    })
    .unwrap();
    ace_xl_sft::store_on_job(&mut params, &controls, false).unwrap();
    assert_eq!(params["inference_steps"], 80);
    assert_eq!(params["guidance_scale"], 1.8);
    assert_eq!(params["shift"], 2.5);
    assert_eq!(params["use_cot_caption"], true);
    assert_eq!(params["keep_caption"], false);

    let intended_lm = ace_xl_sft::lm_request(&params, LM, XL_SFT).unwrap();
    assert_eq!(intended_lm["inference_steps"], 80);
    assert_eq!(intended_lm["guidance_scale"], 1.8);
    assert_eq!(intended_lm["lm_cfg_scale"], 3.0);
    assert_eq!(intended_lm["shift"], 2.5);
    assert_eq!(intended_lm["solver"], "euler");
    assert_eq!(intended_lm["lm_mode"], "generate");
    assert_eq!(intended_lm["use_cot_caption"], true);
    assert_eq!(intended_lm["synth_model"], XL_SFT);

    let captured = Arc::new(Mutex::new((Value::Null, Value::Null)));
    let seen = captured.clone();
    let lm_result = json!({
        "caption": "quiet piano, A lighthouse in the rain",
        "duration": 10.0,
        "audio_codes": vec!["7"; 50].join(","),
        "inference_steps": 8,
        "guidance_scale": 9.9
    });
    let app = Router::new()
        .route(
            "/lm",
            post({
                let seen = seen.clone();
                move |Json(request): Json<Value>| {
                    let seen = seen.clone();
                    async move {
                        seen.lock().unwrap().0 = request;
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
                        seen.lock().unwrap().1 = request;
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
                            ([(CONTENT_TYPE, "audio/wav")], wav::tone(10.0))
                        }
                    }
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let client = EngineClient::new(base.clone(), base, 0.01, 1.0).unwrap();
    let (audio, extension, meta) = client
        .generate(&params, LM, XL_SFT, &CancellationToken::new(), |_| {})
        .await
        .unwrap();
    server.abort();
    assert_eq!(audio, wav::tone(10.0));
    assert_eq!(extension, "wav");
    let (lm, synth) = captured.lock().unwrap().clone();
    assert_eq!(lm["inference_steps"], 80);
    assert_eq!(lm["guidance_scale"], 1.8);
    assert_eq!(lm["shift"], 2.5);
    assert_eq!(lm["lm_temperature"], 0.65);
    assert_eq!(lm["lm_cfg_scale"], 3.0);
    assert_eq!(lm["use_cot_caption"], true);
    assert_eq!(lm["synth_model"], XL_SFT);
    assert_eq!(lm["lm_model"], LM);
    assert_eq!(synth["inference_steps"], 80);
    assert_eq!(synth["guidance_scale"], 1.8);
    assert_eq!(synth["shift"], 2.5);
    assert_eq!(synth["synth_model"], XL_SFT);
    assert_eq!(meta["inference_steps"], 80);
    let overlaid = ace_xl_sft::synth_request(&lm_result, &params, XL_SFT).unwrap();
    assert_eq!(overlaid["inference_steps"], 80);
    assert_eq!(overlaid["guidance_scale"], 1.8);
    assert_eq!(overlaid["shift"], 2.5);
    assert!(overlaid.get("effective_inference_steps").is_none());
}
