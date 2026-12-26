//! The debug tools exist only while the user has them on, only read, and publish nothing.
use super::*;
use tauri::Emitter;

fn switch(server: &MusicServer<tauri::test::MockRuntime>, enabled: bool) {
    let patch = serde_json::from_value(json!({"labs_debug_tools": enabled})).unwrap();
    server.state.db.set_preferences(&patch).unwrap();
}

const CALLS: [(&str, &str); 3] = [
    ("get_debug_report", "{}"),
    ("read_debug_log", r#"{"name":"desktop.log"}"#),
    ("draft_issue", r#"{"title":"Crash","body":"It crashed."}"#),
];

#[tokio::test]
async fn clients_neither_see_nor_reach_nor_switch_on_the_debug_tools() {
    let (_root, server) = fixture();
    let offered = || {
        crate::mcp::debug::NAMES
            .iter()
            .filter(|name| server.offers(name))
            .count()
    };
    assert_eq!(offered(), 0);
    assert!(server.offers("generate_music"));
    for (name, args) in CALLS {
        let args = serde_json::from_str(args).unwrap();
        let refused = call(&server, name, args).await.unwrap_err();
        assert!(refused.contains("Settings > Labs"), "{refused}");
    }
    let args = json!({"labs_debug_tools": true});
    assert!(call(&server, "update_settings", args).await.is_err());
    assert_eq!(offered(), 0);
    switch(&server, true);
    assert_eq!(offered(), CALLS.len());
}

#[tokio::test]
async fn an_agent_reads_the_report_and_logs_and_drafts_an_issue() {
    let (root, server) = fixture();
    switch(&server, true);
    let path = root.path().display().to_string();
    std::fs::create_dir_all(root.path().join("logs")).unwrap();
    let log = format!("started\nERROR could not open {path}/x\n");
    std::fs::write(root.path().join("logs/desktop.log"), log).unwrap();

    let report = call(&server, "get_debug_report", json!({})).await.unwrap();
    assert_eq!(report["logs"][0]["name"], "desktop.log");
    assert!(report["issues"].as_str().unwrap().ends_with("/issues"));
    let args = json!({"name": "desktop.log", "search": "error"});
    let excerpt = call(&server, "read_debug_log", args).await.unwrap();
    assert_eq!(excerpt["text"], "ERROR could not open [app data]/x\n");
    let args = json!({"name": "../music.db"});
    let refused = call(&server, "read_debug_log", args).await.unwrap_err();
    assert!(refused.contains("get_debug_report"), "{refused}");

    let args =
        json!({"title": "Crash & burn", "body": format!("See {path}/x"), "include_report": false});
    let draft = call(&server, "draft_issue", args).await.unwrap();
    assert_eq!(draft["published"], false);
    assert_eq!(draft["body"], "See [app data]/x");
    assert_eq!(draft["body_in_url"], true);
    let url = reqwest::Url::parse(draft["url"].as_str().unwrap()).unwrap();
    assert!(url.path().ends_with("/music-generator-desktop/issues/new"));
    let query: Vec<_> = url.query_pairs().into_owned().collect();
    assert_eq!(query[0], ("title".into(), "Crash & burn".into()));
    assert_eq!(query[1], ("body".into(), "See [app data]/x".into()));

    let args = json!({"title": "Long", "body": "ü".repeat(5000)});
    let draft = call(&server, "draft_issue", args).await.unwrap();
    assert_eq!(draft["body_in_url"], false);
    assert!(draft["url"].as_str().unwrap().ends_with("?title=Long"));
    let body = draft["body"].as_str().unwrap();
    assert!(body.contains("### App and computer") && body.contains("Recent errors"));
    for value in [&report, &excerpt, &draft] {
        assert!(!value.to_string().contains(&path), "{value}");
    }
}

#[tokio::test]
async fn a_stream_wakes_when_settings_are_saved() {
    let (_root, server) = fixture();
    let mut changes = crate::mcp::debug::SettingsChanges::follow(&server.app);
    server.app.emit("settings-changed", ()).unwrap();
    tokio::time::timeout(std::time::Duration::from_secs(10), changes.next())
        .await
        .unwrap();
}
