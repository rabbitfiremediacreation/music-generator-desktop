//! A LoRA decides which service runs, and the service has to prove that it computes with it.
use super::{foreign::helper, *};
use axum::{routing::get, Json, Router};
use serde_json::Value;

fn adapter() -> Adapter {
    Adapter {
        file: "/models/loras/ab/adapter_model.safetensors".into(),
        scale: 0.7,
        sha256: "ab".into(),
    }
}

#[test]
fn both_engines_get_the_file_and_its_strength() {
    let (layout, official) = launch(Path::new("/data"));
    let variant = "ace-music-flash-native-4bit";
    let native = Launch::native(Path::new("/p"), "0.1.0", Path::new("/models"), variant).unwrap();
    for plain in [official, native] {
        let before = plain.arguments(&layout.sessions(), 24_000);
        assert!(!before.iter().any(|argument| argument.contains("lora")));
        let adapted = plain.clone().with_lora(Some(adapter()));
        let arguments = adapted.arguments(&layout.sessions(), 24_000);
        assert_eq!(arguments[..before.len()], before);
        assert_eq!(
            arguments[before.len()..],
            [
                "--lora",
                "/models/loras/ab/adapter_model.safetensors",
                "--lora-scale",
                "0.7"
            ]
        );
        assert_ne!(adapted, plain);
        assert_eq!(adapted, plain.clone().with_lora(Some(adapter())));
        let stronger = Adapter {
            scale: 0.8,
            ..adapter()
        };
        assert_ne!(adapted, plain.with_lora(Some(stronger)));
    }
}

/// A started process whose service reports `info` about itself.
async fn running(launch: Launch, info: Value) -> Running {
    let router = Router::new().route("/api/info", get(move || async move { Json(info) }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    Running {
        launch,
        process: helper("read line"),
        client: Client::new(port).unwrap(),
        port,
        verified: false,
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_service_without_the_requested_lora_is_not_used() {
    let data = tempfile::tempdir().unwrap();
    let (_, plain) = launch(data.path());
    let adapted = plain.clone().with_lora(Some(adapter()));
    let applied = json!({"name": "ab", "sha256": "ab", "scale": 0.7});
    for (launch, info, expected) in [
        (&plain, json!({"readiness": "ready"}), None),
        (
            &adapted,
            json!({"readiness": "ready", "lora": applied}),
            None,
        ),
        (
            &adapted,
            json!({"readiness": "ready"}),
            Some("flash_lora_failed"),
        ),
        (
            &adapted,
            json!({"readiness": "failed"}),
            Some("flash_lora_failed"),
        ),
        (
            &plain,
            json!({"readiness": "failed"}),
            Some("flash_start_failed"),
        ),
    ] {
        let mut running = running(launch.clone(), info).await;
        let result = wait_ready(&mut running, &CancellationToken::new()).await;
        let error = result.err().map(|error| error.to_string());
        assert_eq!(error.as_deref(), expected);
    }
}
