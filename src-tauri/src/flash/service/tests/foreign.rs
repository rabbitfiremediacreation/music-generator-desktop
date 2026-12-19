//! Another program that answers on the port the app chose.
use super::*;
use axum::{routing::get, Json, Router};
use serde_json::Value;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

/// Answer like a service on `port` and count every request beyond the two identity checks.
async fn impostor(identity: Value, config: Value) -> (u16, Arc<AtomicUsize>) {
    let other = Arc::new(AtomicUsize::new(0));
    let counter = other.clone();
    let router = Router::new()
        .route("/api/identity", get(move || async move { Json(identity) }))
        .route(
            "/api/service/config",
            get(move || async move { Json(config) }),
        )
        .fallback(move || async move {
            counter.fetch_add(1, Ordering::SeqCst);
            "unexpected"
        });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(listener, router).await.unwrap() });
    (port, other)
}

/// A helper that lives until its control pipe closes, like the real supervisor.
pub(super) fn helper(script: &str) -> OwnedProcess {
    let child = std::process::Command::new("/bin/sh")
        .args(["-c", script])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    OwnedProcess::from_child(child)
}

#[tokio::test(flavor = "multi_thread")]
async fn foreign_services_receive_no_user_data_and_keep_running() {
    let data = tempfile::tempdir().unwrap();
    let (layout, launch) = launch(data.path());
    for (service, out, script) in [
        ("another", json!(layout.sessions()), "read line"),
        ("acemusic", json!("/somewhere/else"), "read line"),
        // Even matching paths are not enough when the started process has ended.
        ("acemusic", json!(layout.sessions()), "exit 0"),
    ] {
        let (port, other) = impostor(
            json!({"service": service, "version": release::VERSION}),
            json!({"out": out, "models": launch.models}),
        )
        .await;
        let mut process = helper(script);
        while script == "exit 0" && process.alive().unwrap() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let client = Client::new(port).unwrap();
        let mut running = Running {
            launch: launch.clone(),
            process,
            client: client.clone(),
            port,
            verified: false,
        };
        assert_eq!(running.verify(&layout).await.unwrap(), Ownership::Foreign);
        drop(running);
        assert_eq!(other.load(Ordering::SeqCst), 0);
        assert_eq!(client.identity().await.unwrap().service, service);
    }
}
