//! Labs models over MCP: unknown to discovery, and never a way around the desktop switch.
use super::*;
use crate::{
    flash::consent,
    labs::{
        acemusic_cpp::gates::install_engine,
        flash_vulkan::gates::{ready_except_for_switch_and_license, set_switch},
    },
};

/// Switch and error codes of every Labs engine, with one of its models.
const ENGINES: [(&str, &str); 2] = [
    ("flash_vulkan", "ace-music-flash-vulkan-bf16"),
    ("acemusic_cpp", "ace-music-flash-acemusic-cpp-Q8_0"),
];

fn studio(root: &std::path::Path) -> MusicServer<tauri::test::MockRuntime> {
    let state = ready_except_for_switch_and_license(root);
    install_engine(&state.resources);
    consent::accept_for_test(root);
    MusicServer::new(Arc::new(state), tauri::test::mock_app().handle().clone())
}

#[tokio::test]
async fn clients_can_neither_find_nor_switch_on_nor_activate_a_labs_model() {
    let root = tempfile::tempdir().unwrap();
    let server = studio(root.path());
    for args in [json!({}), json!({"view": "installed"})] {
        let models = call(&server, "list_models", args).await.unwrap();
        for (_, synthesis) in ENGINES {
            assert!(!models.to_string().contains(synthesis));
        }
    }
    for (engine, synthesis) in ENGINES {
        let selection =
            json!({"provider": "ace-music-flash", "synthesis": synthesis, "language": ""});
        let song = json!({"model_selection": selection, "prompt": "Warm jazz",
            "instrumental": true, "duration": 10});
        let refused = call(&server, "generate_music", song).await.unwrap_err();
        assert!(refused.contains(&format!("{engine}_disabled")), "{refused}");
        let mut switch = json!({});
        switch[format!("labs_{engine}")] = json!(true);
        assert!(call(&server, "update_settings", switch).await.is_err());
        for args in [
            json!({"selection": selection}),
            json!({"selection": selection, "download_missing": true}),
        ] {
            let refused = call(&server, "set_models", args).await.unwrap_err();
            assert!(
                refused.contains(&format!("{engine}_labs_only")),
                "{refused}"
            );
        }
    }
    let settings = server.state.db.settings().unwrap();
    assert!(!settings.labs_flash_vulkan && !settings.labs_acemusic_cpp);

    set_switch(&server.state, true);
    let (engine, synthesis) = ENGINES[0];
    let selection = json!({"provider": "ace-music-flash", "synthesis": synthesis, "language": ""});
    let refused = call(&server, "set_models", json!({"selection": selection})).await;
    let refused = refused.unwrap_err();
    assert!(
        refused.contains(&format!("{engine}_labs_only")),
        "{refused}"
    );
}
