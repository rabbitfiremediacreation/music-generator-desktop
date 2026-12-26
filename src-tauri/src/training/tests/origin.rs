use super::*;
use crate::{
    remix_origin::fixture::{ace_selection, Library},
    training::{
        export::{write_items, Request},
        origin::ensure_allowed,
    },
};
use serde_json::json;
use tokio_util::sync::CancellationToken;

const FLASH: &str = "ace-music-flash";

/// A dataset with one recording, taken from the song `id` of `library`.
async fn dataset_of(library: Library, id: &str) -> (AppState, String, Dataset, TempDir) {
    let dataset = library.db.create_training_dataset("Night songs").unwrap();
    let state = AppState::new(library.db, library.root.path().join("resources"));
    importing::song(&state, &dataset, id).await.unwrap();
    let loaded = state.db.training_dataset(&dataset).unwrap();
    (state, dataset, loaded, library.root)
}

fn assert_trains_flash_only(dataset: &Dataset) {
    assert_eq!(dataset.recordings[0].trains_only, Some(FLASH));
    ensure_allowed(dataset, FLASH).unwrap();
    for target in ["ace-step", "stable-audio-3", ""] {
        let refused = ensure_allowed(dataset, target).unwrap_err();
        assert_eq!(refused.to_string(), "training_origin", "{target}");
    }
}

#[tokio::test]
async fn a_flash_song_trains_flash_only_even_after_it_was_deleted() {
    let library = Library::new();
    library.flash("flash");
    let (state, id, dataset, _root) = dataset_of(library, "flash").await;
    let origin = dataset.recordings[0].origin.as_ref().unwrap();
    assert_eq!(origin.model.as_ref().unwrap().provider, FLASH);
    assert_eq!(origin.template, None);

    state.db.delete_song("flash").unwrap();
    assert_trains_flash_only(&state.db.training_dataset(&id).unwrap());
}

#[tokio::test]
async fn a_flash_song_without_a_saved_model_is_known_by_its_engine() {
    let library = Library::new();
    library.song("old", Some(FLASH), &json!({}), &json!({}));
    assert_trains_flash_only(&dataset_of(library, "old").await.2);
}

#[tokio::test]
async fn a_chain_of_remixes_keeps_the_limit_of_its_flash_recording() {
    let library = Library::new();
    library.flash("flash");
    let remix = library.remix("cover", "flash");
    let songs = PathBuf::from(library.db.settings().unwrap().songs_dir);
    std::fs::copy(songs.join("flash.wav"), songs.join(format!("{remix}.wav"))).unwrap();
    let last = library.remix("extend", &remix);
    library.delete("flash");
    let (_state, _, dataset, _root) = dataset_of(library, &last).await;
    let origin = dataset.recordings[0].origin.as_ref().unwrap();
    assert_eq!(origin.model.as_ref().unwrap().provider, "ace-step");
    assert_eq!(origin.template.as_ref().unwrap().provider, FLASH);
    assert_trains_flash_only(&dataset);
}

#[tokio::test]
async fn a_song_that_follows_a_flash_score_trains_flash_only_and_so_does_its_remix() {
    for remixed in [false, true] {
        let library = Library::new();
        let params = json!({"model_selection": {"provider": "yue2", "synthesis": "yue2", "language": ""},
            "score_origin": library.flash("flash")});
        library.song("yue2", Some("yue2"), &params, &json!({}));
        let id = if remixed {
            library.remix("cover", "yue2")
        } else {
            "yue2".into()
        };
        let (_state, _, dataset, _root) = dataset_of(library, &id).await;
        let origin = dataset.recordings[0].origin.as_ref().unwrap();
        assert_eq!(origin.score.as_ref().unwrap().provider, FLASH);
        assert_trains_flash_only(&dataset);
    }
}

#[tokio::test]
async fn other_songs_and_files_have_no_limit() {
    let library = Library::new();
    let ace = json!({"model_selection": ace_selection()});
    library.song("ace", Some("acestep_cpp"), &ace, &json!({}));
    let (_state, _, dataset, _root) = dataset_of(library, "ace").await;
    assert_eq!(dataset.recordings[0].trains_only, None);
    ensure_allowed(&dataset, "ace-step").unwrap();

    let dataset = Studio::ready(1, 1).await.dataset();
    assert_eq!(dataset.recordings[0].origin, None);
    ensure_allowed(&dataset, "stable-audio-3").unwrap();
}

#[tokio::test]
async fn the_export_refuses_a_forbidden_target_before_it_writes_anything() {
    let library = Library::new();
    library.flash("flash");
    let (state, id, dataset, _root) = dataset_of(library, "flash").await;
    let recording = &dataset.recordings[0];
    let right = RecordingChange {
        usage_right: Some(UsageRight::Own),
        ..Default::default()
    };
    state
        .db
        .update_training_recording(&recording.id, &right)
        .unwrap();
    let folder = tempfile::tempdir().unwrap();
    let export = |target, split| {
        let request = Request {
            dataset: &id,
            target,
            split,
            rate: RATE,
        };
        write_items(&state.db, request, folder.path(), &CancellationToken::new())
    };
    for split in [Split::Train, Split::HeldOut] {
        let refused = export("ace-step", split).unwrap_err();
        assert_eq!(refused.to_string(), "training_origin");
    }
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);
    assert_eq!(export(FLASH, Split::Train).unwrap().len(), 1);
}
