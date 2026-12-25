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
pub(super) async fn running(launch: Launch, info: Value) -> Running {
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

/// FLASH_LORA_PROGRAM is the engine or a start script for the official service, FLASH_LORA_VARIANT
/// the profile, FLASH_LORA_MODEL the folder with the model files and FLASH_LORA_FILE the adapter.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "needs an engine, the model files, a LoRA and suitable hardware"]
async fn a_real_service_confirms_the_lora_the_app_added() {
    let variable = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("Set {name}"));
    let (program, variant) = (
        variable("FLASH_LORA_PROGRAM"),
        variable("FLASH_LORA_VARIANT"),
    );
    let root = tempfile::tempdir().unwrap();
    let (data, models) = (root.path().join("data"), root.path().join("models"));
    std::fs::create_dir_all(&data).unwrap();
    let model = models.join(release::MODEL_FOLDER);
    std::fs::create_dir_all(model.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(variable("FLASH_LORA_MODEL"), model).unwrap();
    let chosen = variable("FLASH_LORA_FILE").into();
    let (label, cancel) = (Default::default(), CancellationToken::new());
    let adapter = crate::lora::local::import(&data, &models, chosen, label, &cancel)
        .await
        .unwrap();
    let id = adapter.id();
    let selection = crate::catalog::Selection {
        provider: crate::flash::PROVIDER.into(),
        synthesis: variant.clone(),
        language: String::new(),
    };
    let params = json!({"lora": {"id": id, "scale": 0.7}, "lora_adapter": {"id": id}});
    let layout = Layout::new(&data);
    let launch = match Launch::native(Path::new(&program), "0.1.0", &models, &variant) {
        Ok(launch) => launch,
        Err(_) => Launch {
            program: program.into(),
            ..Launch::new(&layout, &models, &variant).unwrap()
        },
    }
    .with_lora(Adapter::saved(&data, &models, &selection, &params).unwrap());
    let (service, cancel) = (Service::default(), CancellationToken::new());
    let client = service.start(&layout, &launch, &cancel).await.unwrap();
    let applied = client.info().await.unwrap().lora.unwrap();
    assert_eq!(applied.sha256, id);
    let port = || service.running.lock().unwrap().as_ref().unwrap().port;
    let before = port();
    service.start(&layout, &launch, &cancel).await.unwrap();
    assert_eq!(port(), before, "the loaded model is used again");
    service.stop();
}
