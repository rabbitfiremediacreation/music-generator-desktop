use super::*;
use crate::training::files::{recordings_in, ChosenFiles};

#[tokio::test]
async fn an_import_copies_the_file_and_leaves_the_original_alone() {
    let studio = Studio::new();
    let original = studio.file("Rain.wav", 200, 1);
    let bytes = std::fs::read(&original).unwrap();
    studio.add(&original).await.unwrap();

    let id = &studio.dataset().recordings[0].id;
    let copy = importing::audio(&studio.db().root, id).unwrap();
    assert_eq!(std::fs::read(&original).unwrap(), bytes);
    std::fs::remove_file(original).unwrap();
    assert_eq!(std::fs::read(copy).unwrap(), bytes);
    assert_eq!(studio.db().training_peaks(id).unwrap().len(), 160);
}

#[tokio::test]
async fn compressed_files_keep_their_source_beside_a_decoded_version() {
    let studio = Studio::new();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/analysis");
    for name in ["tone.flac", "tone-aac.m4a", "tone-vorbis.ogg"] {
        let other = studio.db().create_training_dataset(name).unwrap();
        let path = fixtures.join(name);
        importing::file(&studio.state, &other, &path).await.unwrap();
        let recording = &studio.db().training_dataset(&other).unwrap().recordings[0];
        let audio = importing::audio(&studio.db().root, &recording.id).unwrap();
        assert!(audio.ends_with("decoded.wav") && recording.seconds > 0.1);
        let source = audio
            .with_file_name("source")
            .with_extension(path.extension().unwrap());
        assert_eq!(std::fs::read(source).unwrap(), std::fs::read(path).unwrap());
    }
}

#[tokio::test]
async fn a_compressed_file_with_a_wrong_name_is_decoded_too() {
    let studio = Studio::new();
    let flac = include_bytes!("../../../tests/fixtures/analysis/tone.flac");
    let path = studio.root.path().join("tone.wav");
    std::fs::write(&path, flac).unwrap();
    studio.add(&path).await.unwrap();
    let id = &studio.dataset().recordings[0].id;
    let audio = importing::audio(&studio.db().root, id).unwrap();
    assert!(audio.ends_with("decoded.wav"));
}

#[tokio::test]
async fn the_same_sound_enters_a_dataset_only_once() {
    let studio = Studio::new();
    let first = studio.file("One.wav", 200, 1);
    let mut tagged = std::fs::read(&first).unwrap();
    tagged.extend(b"LIST\x04\0\0\0INFO");
    let second = studio.root.path().join("Two.wav");
    std::fs::write(&second, tagged).unwrap();

    studio.add(&first).await.unwrap();
    let error = studio.add(&second).await.unwrap_err();
    assert_eq!(error.to_string(), "training_duplicate");
    assert_eq!(studio.dataset().recordings.len(), 1);
    assert_eq!(studio.copies(), 1);

    let other = studio.db().create_training_dataset("Other").unwrap();
    importing::file(&studio.state, &other, &second)
        .await
        .unwrap();
}

#[tokio::test]
async fn failed_imports_say_why_and_leave_nothing_behind() {
    let studio = Studio::new();
    let broken = studio.root.path().join("Broken.wav");
    std::fs::write(&broken, "no audio").unwrap();
    let text = studio.root.path().join("notes.txt");
    std::fs::write(&text, "no audio").unwrap();
    for (path, code) in [(&broken, "training_audio_format"), (&text, "audio_type")] {
        assert_eq!(studio.add(path).await.unwrap_err().to_string(), code);
    }
    let path = studio.file("Rain.wav", 200, 1);
    let lost = importing::file(&studio.state, "missing", &path).await;
    assert_eq!(lost.unwrap_err().to_string(), "training_dataset_missing");
    assert_eq!(studio.copies(), 0);
}

#[tokio::test]
async fn a_dropped_file_is_named_after_its_file_only() {
    let studio = Studio::new();
    let data = std::fs::read(studio.file("Rain.wav", 200, 1)).unwrap();
    importing::upload(&studio.state, &studio.dataset, "album/Rain 2.wav", data)
        .await
        .unwrap();
    assert_eq!(studio.dataset().recordings[0].name, "Rain 2");
}

#[tokio::test]
async fn a_start_removes_only_copies_without_a_dataset() {
    let studio = Studio::ready(1, 1).await;
    let folder = crate::training::recordings(&studio.db().root);
    let orphan = "0".repeat(32);
    for name in [&*orphan, ".recording-abc", "notes"] {
        std::fs::create_dir(folder.join(name)).unwrap();
    }
    let db = Database::open(&studio.db().root).unwrap();
    assert!(!folder.join(orphan).exists() && !folder.join(".recording-abc").exists());
    assert!(folder.join("notes").exists());
    let id = &db.training_dataset(&studio.dataset).unwrap().recordings[0].id;
    assert!(importing::audio(&db.root, id).is_ok());
}

#[test]
fn a_folder_gives_all_recordings_in_it_by_path() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("album/.cache")).unwrap();
    for name in [
        "b.MP3",
        "a.wav",
        "notes.txt",
        ".hidden.wav",
        "album/c.flac",
        "album/.cache/d.wav",
    ] {
        std::fs::write(root.path().join(name), "").unwrap();
    }
    let found = recordings_in(root.path()).unwrap();
    let names = ["a.wav", "album/c.flac", "b.MP3"].map(|name| root.path().join(name));
    assert_eq!(found, names);
}

#[test]
fn a_chosen_file_is_used_once_and_forgotten_by_the_next_choice() {
    let files = ChosenFiles::default();
    let first = files.replace(vec!["/music/a.wav".into(), "/music/b.wav".into()]);
    assert_eq!(first[0].name, "a.wav");
    assert_eq!(files.take(first[0].id).unwrap(), Path::new("/music/a.wav"));
    assert!(files.take(first[0].id).is_err());
    files.replace(Vec::new());
    assert!(files.take(first[1].id).is_err());
}
