use super::*;

fn access() -> Access {
    Access {
        authorization: format!("Bearer {}", "a".repeat(64)),
        authorities: vec!["127.0.0.1:9876".into()],
        cancellation: tokio_util::sync::CancellationToken::new(),
    }
}

fn headers() -> HeaderMap {
    let mut headers = HeaderMap::new();
    headers.insert(header::HOST, "127.0.0.1:9876".parse().unwrap());
    headers.insert(
        header::AUTHORIZATION,
        access().authorization.parse().unwrap(),
    );
    headers
}

#[test]
fn requires_token_and_direct_local_authority_without_browser_origin() {
    assert_eq!(access().check(&headers()), Ok(()));
    let mut request = headers();
    request.remove(header::AUTHORIZATION);
    assert_eq!(access().check(&request), Err(StatusCode::UNAUTHORIZED));
    let mut request = headers();
    request.insert(
        header::AUTHORIZATION,
        format!("Bearer {}", "b".repeat(64)).parse().unwrap(),
    );
    assert_eq!(access().check(&request), Err(StatusCode::UNAUTHORIZED));
    for host in ["evil.example:9876", "localhost:9876", "127.0.0.1:4321"] {
        let mut request = headers();
        request.insert(header::HOST, host.parse().unwrap());
        assert_eq!(access().check(&request), Err(StatusCode::FORBIDDEN));
    }
    for origin in ["null", "https://example.com", "http://127.0.0.1:9876"] {
        let mut request = headers();
        request.insert(header::ORIGIN, origin.parse().unwrap());
        assert_eq!(access().check(&request), Err(StatusCode::FORBIDDEN));
    }
}

#[test]
fn token_configuration_rejects_weak_or_header_injecting_values() {
    assert!(validate_token(&"a".repeat(64)).is_ok());
    assert!(validate_token("short").is_err());
    assert!(validate_token(&format!("{}\r\nInjected: true", "a".repeat(64))).is_err());
}

#[test]
fn credentials_are_private_and_shutdown_preserves_replacement() {
    let root = tempfile::tempdir().unwrap();
    let info = ConnectionInfo {
        url: "http://127.0.0.1:1234/mcp".into(),
        token: "a".repeat(64),
        pid: 1,
        ca_der_base64: None,
    };
    let descriptor = ConnectionFile::create(root.path(), info.clone()).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&descriptor.path)
                .unwrap()
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
    }
    let replacement = ConnectionInfo { pid: 2, ..info };
    let next = ConnectionFile::create(root.path(), replacement).unwrap();
    drop(descriptor);
    assert!(next.path.exists());
    let path = next.path.clone();
    drop(next);
    assert!(!path.exists());
}

#[cfg(unix)]
#[tokio::test]
async fn http_client_controls_the_shared_library_and_enforces_access() {
    use crate::{db::Database, types::GenerateRequest};
    use serde_json::{json, Value};
    use tauri::test::{mock_builder, mock_context, noop_assets};
    use tauri::Emitter;
    let root = tempfile::tempdir().unwrap();
    let state = Arc::new(AppState::new(
        Database::open(root.path()).unwrap(),
        root.path().into(),
    ));
    let song_id = state
        .db
        .enqueue(&GenerateRequest {
            prompt: "Test fixture: soft piano".into(),
            ..Default::default()
        })
        .unwrap()
        .remove(0);
    state.db.claim_next().unwrap();
    let app = mock_builder().build(mock_context(noop_assets())).unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let token = "test-token-012345678901234567890123456789";
    let cancellation = state.runtime.cancellation();
    let router = router(
        state.clone(),
        app.handle().clone(),
        vec![address.to_string()],
        token.into(),
        cancellation.clone(),
    );
    let server = tokio::spawn(async move {
        axum::serve(listener, router)
            .with_graceful_shutdown(cancellation.cancelled_owned())
            .await
            .unwrap();
    });
    let url = format!("http://{address}/mcp");
    let client = reqwest::Client::builder().no_proxy().build().unwrap();
    let post = |body: Value| {
        client
            .post(&url)
            .bearer_auth(token)
            .header("Accept", "application/json, text/event-stream")
            .header(
                "MCP-Protocol-Version",
                body.pointer("/params/_meta/io.modelcontextprotocol~1protocolVersion")
                    .and_then(Value::as_str)
                    .unwrap_or("2025-11-25"),
            )
            .json(&body)
    };
    let init = json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{
        "protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"integration-test","version":"1"}
    }});
    assert_eq!(
        client.post(&url).json(&init).send().await.unwrap().status(),
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        post(init.clone())
            .header("Origin", "https://example.com")
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        post(init.clone())
            .header("Host", "attacker.example")
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::FORBIDDEN
    );
    let initialized: Value = post(init)
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(initialized["result"]["protocolVersion"], "2025-11-25");
    assert_eq!(
        initialized["result"]["serverInfo"]["name"],
        "music-generator"
    );
    let list: Value = post(json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}))
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    let tools = list["result"]["tools"].as_array().unwrap();
    assert!(tools.iter().any(|tool| tool["name"] == "generate_music"));
    assert!(tools.iter().any(|tool| tool["name"] == "export_file"));
    let folder: Value = post(
        json!({"jsonrpc":"2.0","id":3,"method":"tools/call","params":{
            "name":"save_folder","arguments":{"name":"MCP integration"}
        }}),
    )
    .send()
    .await
    .unwrap()
    .error_for_status()
    .unwrap()
    .json()
    .await
    .unwrap();
    let folder_id = folder["result"]["structuredContent"]["result"]["id"]
        .as_str()
        .unwrap();
    assert_eq!(state.db.folders().unwrap()["folders"][0]["id"], folder_id);
    let song: Value = post(
        json!({"jsonrpc":"2.0","id":4,"method":"tools/call","params":{
            "name":"get_song","arguments":{"id":song_id}
        }}),
    )
    .send()
    .await
    .unwrap()
    .error_for_status()
    .unwrap()
    .json()
    .await
    .unwrap();
    assert_eq!(
        song["result"]["structuredContent"]["result"]["status"],
        "running"
    );
    assert_eq!(
        state.db.song(&song_id).unwrap().status,
        "running",
        "MCP must not open a second database and reset active jobs"
    );
    let meta = json!({
        "io.modelcontextprotocol/protocolVersion":"2026-07-28",
        "io.modelcontextprotocol/clientCapabilities":{},
        "io.modelcontextprotocol/clientInfo":{"name":"modern-integration-test","version":"1"}
    });
    let discover: Value =
        post(json!({"jsonrpc":"2.0","id":5,"method":"server/discover","params":{"_meta":meta}}))
            .header("Mcp-Method", "server/discover")
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap()
            .json()
            .await
            .unwrap();
    assert!(discover["result"]["supportedVersions"]
        .as_array()
        .unwrap()
        .contains(&json!("2026-07-28")));
    let modern_song: Value = post(
        json!({"jsonrpc":"2.0","id":6,"method":"tools/call","params":{
            "name":"get_song","arguments":{"id":song_id},"_meta":meta
        }}),
    )
    .header("Mcp-Method", "tools/call")
    .header("Mcp-Name", "get_song")
    .send()
    .await
    .unwrap()
    .error_for_status()
    .unwrap()
    .json()
    .await
    .unwrap();
    assert_eq!(
        modern_song["result"]["structuredContent"]["result"]["status"],
        "running"
    );
    let extensions = &discover["result"]["capabilities"]["extensions"];
    assert!(extensions["io.modelcontextprotocol/tasks"].is_object());
    assert!(extensions["io.modelcontextprotocol/skills"].is_object());
    let mut asking = meta.clone();
    asking["io.modelcontextprotocol/clientCapabilities"] = json!({"elicitation":{"form":{}}});
    let delete_folder = |id: u64, responses: Option<Value>| {
        let mut params =
            json!({"name":"delete_folder","arguments":{"id":folder_id},"_meta":asking});
        if let Some(responses) = responses {
            params["inputResponses"] = responses;
        }
        post(json!({"jsonrpc":"2.0","id":id,"method":"tools/call","params":params}))
            .header("Mcp-Method", "tools/call")
            .header("Mcp-Name", "delete_folder")
    };
    let question: Value = delete_folder(7, None)
        .send()
        .await
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(
        question["result"]["resultType"], "input_required",
        "{question}"
    );
    assert_eq!(
        question["result"]["inputRequests"]["confirm"]["method"],
        "elicitation/create"
    );
    assert_eq!(state.db.folders().unwrap()["folders"][0]["id"], folder_id);
    let confirmed: Value = delete_folder(
        8,
        Some(json!({"confirm":{"action":"accept","content":{"confirm":true}}})),
    )
    .send()
    .await
    .unwrap()
    .error_for_status()
    .unwrap()
    .json()
    .await
    .unwrap();
    assert_eq!(
        confirmed["result"]["structuredContent"]["result"]["deleted"], true,
        "{confirmed}"
    );
    assert!(state.db.folders().unwrap()["folders"]
        .as_array()
        .unwrap()
        .is_empty());
    let oversized = " ".repeat(MAX_REQUEST_BYTES + 1);
    assert_eq!(
        post(json!({}))
            .body(oversized)
            .send()
            .await
            .unwrap()
            .status(),
        StatusCode::PAYLOAD_TOO_LARGE
    );
    let listen = post(
        json!({"jsonrpc":"2.0","id":9,"method":"subscriptions/listen","params":{
            "notifications":{"toolsListChanged":true},"_meta":meta
        }}),
    )
    .header("Mcp-Method", "subscriptions/listen")
    .send();
    let offers_debug_tools = || async {
        let list: Value = post(json!({"jsonrpc":"2.0","id":10,"method":"tools/list"}))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        list["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|tool| tool["name"] == "draft_issue")
    };
    assert!(!offers_debug_tools().await);
    let _listening = tokio::time::timeout(std::time::Duration::from_secs(10), async {
        let mut listening = listen.await.unwrap().error_for_status().unwrap();
        let mut events = String::new();
        for announced in 1..=2 {
            while events.matches("notifications/tools/list_changed").count() < announced {
                let chunk = listening.chunk().await.unwrap().expect("open stream");
                events.push_str(std::str::from_utf8(&chunk).unwrap());
            }
            // The user turns on the debug tools while the client listens.
            let switch = serde_json::from_value(json!({"labs_debug_tools":true})).unwrap();
            state.db.set_preferences(&switch).unwrap();
            app.emit("settings-changed", ()).unwrap();
        }
        listening
    })
    .await
    .expect("the stream announces the tool list and its change");
    assert!(offers_debug_tools().await);
    println!("MCP HTTP integration: legacy initialize + modern discovery, {} tools, authenticated folder creation, shared running song, Origin/Host/token guards and 1 MiB limit passed.", tools.len());
    state.begin_shutdown();
    tokio::time::timeout(std::time::Duration::from_secs(3), server)
        .await
        .unwrap()
        .unwrap();
}
