use super::*;
use crate::{
    error::Result,
    mastering::audio::Source,
    training::export::{write_items, Item, Request},
};
use serde_json::json;
use tokio_util::sync::CancellationToken;

fn export(studio: &Studio, split: Split, rate: u32, folder: &Path) -> Result<Vec<Item>> {
    let cancel = CancellationToken::new();
    let request = Request {
        dataset: &studio.dataset,
        target: "ace-step",
        split,
        rate,
    };
    write_items(studio.db(), request, folder, &cancel)
}

fn bytes(items: &[Item]) -> Vec<Vec<u8>> {
    let files = items.iter().map(|item| std::fs::read(&item.audio).unwrap());
    files.collect()
}

#[tokio::test]
async fn an_unchanged_clip_gives_the_same_file_whatever_else_changes() {
    let studio = Studio::ready(2, 2).await;
    let (first, second) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let before = export(&studio, Split::Train, 44_100, first.path()).unwrap();
    studio.caption(&studio.dataset().recordings[0].clips[0].id, "Corrected");
    let after = export(&studio, Split::Train, 44_100, second.path()).unwrap();

    assert_eq!(bytes(&before), bytes(&after));
    assert_eq!(after[0].caption, "Corrected");
    assert_eq!(before[1].caption, after[1].caption);
}

#[tokio::test]
async fn a_clip_holds_its_section_at_the_requested_rate() {
    let studio = Studio::ready(1, 4).await;
    let clip = &studio.dataset().recordings[0].clips[0].id;
    let section = ClipChange {
        start: Some(1.0),
        end: Some(2.5),
        ..Default::default()
    };
    studio.db().update_training_clip(clip, &section).unwrap();
    let folder = tempfile::tempdir().unwrap();
    for rate in [RATE, 44_100, 48_000] {
        let items = export(&studio, Split::Train, rate, folder.path()).unwrap();
        let wav = Source::open(&items[0].audio).unwrap();
        assert_eq!((wav.rate, wav.channels), (rate, 2));
        assert_eq!(wav.frames, u64::from(rate) * 3 / 2);
    }
    let items = export(&studio, Split::Train, RATE, folder.path()).unwrap();
    let id = &studio.dataset().recordings[0].id;
    let whole = importing::audio(&studio.db().root, id).unwrap();
    let whole = Source::read_all(&whole).unwrap();
    assert_eq!(
        Source::read_all(&items[0].audio).unwrap(),
        whole[8_000..20_000]
    );
}

#[tokio::test]
async fn both_sides_of_the_split_are_exported_apart() {
    let studio = Studio::ready(5, 1).await;
    let folder = tempfile::tempdir().unwrap();
    let captions = |split| -> Vec<String> {
        let items = export(&studio, split, RATE, folder.path()).unwrap();
        items.into_iter().map(|item| item.caption).collect()
    };
    assert_eq!(
        captions(Split::Train),
        ["Take 0", "Take 1", "Take 2", "Take 3"]
    );
    assert_eq!(captions(Split::HeldOut), ["Take 4"]);
}

#[tokio::test]
async fn items_have_the_fields_of_the_trainers_and_no_unknown_facts() {
    let studio = Studio::ready(1, 1).await;
    let folder = tempfile::tempdir().unwrap();
    let recording = &studio.dataset().recordings[0];
    let audio = folder.path().join(format!("{}.wav", recording.clips[0].id));
    let items = export(&studio, Split::Train, RATE, folder.path()).unwrap();
    let expected = json!([{"audio": audio, "caption": "Take 0"}]);
    assert_eq!(serde_json::to_value(items).unwrap(), expected);

    let facts = RecordingChange {
        language: Some("de".into()),
        bpm: Some(92),
        key: Some("A minor".into()),
        ..Default::default()
    };
    let lyrics = ClipChange {
        lyrics: Some("Zug um Zug".into()),
        ..Default::default()
    };
    let db = studio.db();
    db.update_training_recording(&recording.id, &facts).unwrap();
    db.update_training_clip(&recording.clips[0].id, &lyrics)
        .unwrap();
    let items = export(&studio, Split::Train, RATE, folder.path()).unwrap();
    let expected = json!([{
        "audio": audio, "caption": "Take 0", "lyrics": "Zug um Zug",
        "language": "de", "bpm": 92, "key": "A minor",
    }]);
    assert_eq!(serde_json::to_value(items).unwrap(), expected);
}

#[tokio::test]
async fn an_unfinished_dataset_is_not_exported() {
    let studio = Studio::new();
    studio.add(&studio.file("Rain.wav", 200, 1)).await.unwrap();
    let folder = tempfile::tempdir().unwrap();
    let error = export(&studio, Split::Train, RATE, folder.path()).unwrap_err();
    assert_eq!(error.to_string(), "training_not_ready");
    assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);
}
