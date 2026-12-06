use axum::{
    extract::Query,
    http::header::CONTENT_TYPE,
    routing::{get, post},
    Json, Router,
};
use music_generator::engine::ace::{self, FAMILY_BASE};
use music_generator::engine::client::EngineClient;
use serde_json::{json, Value};
use std::collections::HashMap;
use tokio_util::sync::CancellationToken;
#[path = "support/wav.rs"]
mod wav;

fn base_params() -> Value {
    json!({
        "caption": "A lighthouse in the rain",
        "style": "quiet piano",
        "lyrics": "[Instrumental]",
        "duration": 30.0,
        "seed": 42,
        "inference_steps": 120,
        "lm_temperature": 0.65,
        "use_cot_caption": false,
        "model_selection": {
            "provider": "ace-step",
            "synthesis": "acestep-v15-base-Q8_0.gguf",
            "language": "acestep-5Hz-lm-0.6B-Q8_0.gguf"
        },
        "ace": {
            "shift": 2.5,
            "guidance_scale": 1.8,
            "lm_cfg_scale": 3.0,
            "lm_seed": 971,
            "lm_negative_prompt": "overdriven guitars",
            "latent_shift": -0.2,
            "latent_rescale": 1.15,
            "output_format": "wav24",
            "peak_clip": 39
        }
    })
}

#[test]
fn base_profile_is_the_pinned_non_turbo_family() {
    let profile = ace::base_profile();
    assert_eq!(profile.family, FAMILY_BASE);
    assert!(!profile.turbo);
    assert_eq!(profile.engine_auto_steps, 50);
    assert_eq!(profile.catalog_recommended_steps, 80);
    assert_eq!(profile.engine_auto_shift, 1.0);
    assert_eq!(
        ace::PINNED_REVISION,
        "b7ba6d9ce2f19ca7627fb8f340032c3ebe8ae253"
    );
}

#[tokio::test]
async fn non_default_base_shift_reaches_lm_and_synth() {
    ace::validate_runner_values(&base_params()).unwrap();
    let params = base_params();
    let expected = ace::effective_base_values(&params, "acestep-v15-base-Q8_0.gguf");
    assert_eq!(expected["inference_steps"], 120);
    assert_eq!(expected["shift"], 2.5);
    assert_eq!(expected["guidance_scale"], 1.8);
    assert_eq!(expected["lm_cfg_scale"], 3.0);
    assert_eq!(expected["lm_temperature"], 0.65);

    let app = Router::new()
        .route(
            "/lm",
            post(|Json(request): Json<Value>| async move {
                assert_eq!(request["inference_steps"], 120);
                assert_eq!(request["shift"], 2.5);
                assert_eq!(request["guidance_scale"], 1.8);
                assert_eq!(request["lm_cfg_scale"], 3.0);
                assert_eq!(request["lm_seed"], 971);
                assert_eq!(request["lm_negative_prompt"], "overdriven guitars");
                assert_eq!(request["lm_temperature"], 0.65);
                assert_eq!(request["use_cot_caption"], false);
                assert_eq!(request["lyrics"], "[Instrumental]");
                assert_eq!(request["synth_model"], "acestep-v15-base-Q8_0.gguf");
                Json(json!({"id": "lm"}))
            }),
        )
        .route(
            "/synth",
            post(|Json(request): Json<Value>| async move {
                assert_eq!(request["inference_steps"], 120);
                assert_eq!(request["shift"], 2.5);
                assert_eq!(request["guidance_scale"], 1.8);
                assert_eq!(request["latent_shift"], -0.2);
                assert_eq!(request["latent_rescale"], 1.15);
                assert_eq!(request["output_format"], "wav24");
                assert_eq!(request["peak_clip"], 39);
                assert_eq!(request["lyrics"], "[Instrumental]");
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
                            "caption": "Different model description",
                            "duration": 85,
                            "output_format": "mp3",
                            "peak_clip": 999,
                            "audio_codes": vec!["7"; 425].join(","),
                        }))
                        .unwrap(),
                    )
                } else {
                    let metadata = json!([{
                        "inference_steps_limit": 200,
                        "effective_inference_steps": 120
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
            "acestep-v15-base-Q8_0.gguf",
            &CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap();
    server.abort();
    assert_eq!(audio, wav::tone(30.0));
    assert_eq!(extension, "wav");
    assert_eq!(meta["inference_steps"], 120);
    assert_eq!(meta["shift"], 2.5);
    assert_eq!(meta["guidance_scale"], 1.8);
    assert_eq!(params["ace"]["shift"], 2.5);
}

#[tokio::test]
async fn saved_audio_codes_reach_synthesis_without_contacting_the_lm() {
    let app = Router::new()
        .route(
            "/synth",
            post(|Json(request): Json<Value>| async move {
                assert_eq!(request["audio_codes"], "3101,11837,27514");
                assert_eq!(request["output_format"], "mp3");
                assert_eq!(request["mp3_bitrate"], 192);
                Json(json!({"id": "synth"}))
            }),
        )
        .route(
            "/job",
            get(|Query(query): Query<HashMap<String, String>>| async move {
                if !query.contains_key("result") {
                    return (
                        [(CONTENT_TYPE, "application/json")],
                        br#"{"status":"done"}"#.to_vec(),
                    );
                }
                let mut mp3 = vec![0xff, 0xfb, 0xb4, 0];
                mp3.resize(576, 0); // A 192 kbps MPEG1 Layer III frame at 48 kHz.
                ([(CONTENT_TYPE, "audio/mpeg")], mp3)
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    let client = EngineClient::new(base.clone(), base, 0.01, 1.0).unwrap();
    let params = json!({
        "caption": "Piano", "lyrics": "[Instrumental]", "seed": 12, "inference_steps": 8,
        "ace": {"audio_codes": "3101,11837,27514", "output_format": "mp3", "mp3_bitrate": 192}
    });
    let (_, extension, metadata) = client
        .generate(
            &params,
            "lm.gguf",
            "acestep-v15-base-Q8_0.gguf",
            &CancellationToken::new(),
            |_| {},
        )
        .await
        .unwrap();
    server.abort();
    assert_eq!(extension, "mp3");
    assert_eq!(metadata["duration_source"], "mp3");
    assert_eq!(metadata["duration"], 0.024);
}
