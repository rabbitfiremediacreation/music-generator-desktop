//! VST 3 effects over MCP: agents see that a master uses one, and never start foreign code.
use super::{
    call,
    versions::{studio, SONG},
};
use serde_json::json;

#[tokio::test]
async fn agents_only_read_the_name_of_an_effect() {
    let (_root, server) = studio();
    let state = &server.state;
    let effect = json!({"bundle": "/Users/me/a.vst3", "class_id": "AB", "name": "Tape", "vendor": "Maker", "state": "c3RhdGU="});
    let chosen = json!({"id": SONG, "tracks": false, "effect": effect});
    if call(&server, "master_song", chosen).await.is_ok() {
        assert_eq!(state.db.master_effect(SONG).unwrap(), None);
        let master = state.db.song(SONG).unwrap().master.unwrap();
        state.db.cancel_master(&master.id).unwrap();
    }
    let switch = json!({"labs_vst3": true});
    assert!(call(&server, "update_settings", switch).await.is_err());
    assert!(!state.db.settings().unwrap().labs_vst3);

    let recipe: crate::mastering::effect::Recipe =
        serde_json::from_value(json!({"tracks": false, "effect": effect})).unwrap();
    state.db.enqueue_master(SONG, recipe).unwrap();
    let song = call(&server, "get_song", json!({"id": SONG}))
        .await
        .unwrap();
    assert_eq!(song["master"]["effect"], "Tape");
    for hidden in ["a.vst3", "c3RhdGU="] {
        assert!(!song.to_string().contains(hidden), "{hidden}: {song}");
    }
}
