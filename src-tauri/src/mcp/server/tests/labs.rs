//! Labs models over MCP: unknown to discovery, and never a way around the desktop switch.
use super::*;
use crate::{
    flash::consent,
    labs::flash_vulkan::gates::{ready_except_for_switch_and_license, set_switch},
};

const SYNTHESIS: &str = "ace-music-flash-vulkan-bf16";

fn studio(root: &std::path::Path) -> MusicServer<tauri::test::MockRuntime> {
    let state = ready_except_for_switch_and_license(root);
    consent::accept_for_test(root);
    MusicServer::new(Arc::new(state), tauri::test::mock_app().handle().clone())
}

fn selection() -> Value {
    json!({"provider": "ace-music-flash", "synthesis": SYNTHESIS, "language": ""})
}

#[tokio::test]
async fn clients_can_neither_find_nor_switch_on_nor_activate_the_labs_model() {
    let root = tempfile::tempdir().unwrap();
    let server = studio(root.path());
    for args in [json!({}), json!({"view": "installed"})] {
        let models = call(&server, "list_models", args).await.unwrap();
        assert!(!models.to_string().contains(SYNTHESIS));
    }
    let song = json!({"model_selection": selection(), "prompt": "Warm jazz",
        "instrumental": true, "duration": 10});
    let refused = call(&server, "generate_music", song).await.unwrap_err();
    assert!(refused.contains("flash_vulkan_disabled"), "{refused}");
    let switch = json!({"labs_flash_vulkan": true});
    assert!(call(&server, "update_settings", switch).await.is_err());
    assert!(!server.state.db.settings().unwrap().labs_flash_vulkan);

    set_switch(&server.state, true);
    for args in [
        json!({"selection": selection()}),
        json!({"selection": selection(), "download_missing": true}),
    ] {
        let refused = call(&server, "set_models", args).await.unwrap_err();
        assert!(refused.contains("flash_vulkan_labs_only"), "{refused}");
    }
}
