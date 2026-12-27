use super::{super::retake::tests::store, *};
use serde_json::json;
use std::io::Write;

fn library() -> (tempfile::TempDir, Database) {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    (root, db)
}

/// Save the state of a session as its engine does.
pub(in crate::flash) fn save(db: &Database, engine: Engine, session: &str, tokens: &[u32]) {
    let folder = engine.sessions(&Layout::new(&db.root)).join("versions");
    let folder = folder.join(session);
    std::fs::create_dir_all(&folder).unwrap();
    let saved = match engine {
        Engine::Native => json!({"state": {"music": tokens}}),
        Engine::Official => {
            save_checkpoint(&folder.join("compute-1.npz"), tokens);
            json!({"id": session, "checkpoint": "compute-1.npz"})
        }
    };
    std::fs::write(folder.join("session.json"), saved.to_string()).unwrap();
}

/// What NumPy writes for a text beside the arrays of the same archive.
fn save_checkpoint(file: &Path, tokens: &[u32]) {
    let text = json!({"options": {"caption": "Öl 🎵"}, "state": {"music_tokens": tokens}});
    let text = text.to_string();
    let header = format!(
        "{{'descr': '<U{}', 'fortran_order': False, 'shape': (), }}\n",
        text.chars().count()
    );
    let mut array = b"\x93NUMPY\x01\x00".to_vec();
    array.extend((header.len() as u16).to_le_bytes());
    array.extend(header.bytes());
    array.extend(text.chars().flat_map(|unit| u32::from(unit).to_le_bytes()));
    let mut archive = zip::ZipWriter::new(File::create(file).unwrap());
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    archive.start_file("latent.npy", options).unwrap();
    archive.write_all(b"other").unwrap();
    archive.start_file("metadata.npy", options).unwrap();
    archive.write_all(&array).unwrap();
    archive.finish().unwrap();
}

#[test]
fn a_song_from_before_the_fingerprint_is_known_by_its_kept_tokens() {
    for engine in [Engine::Native, Engine::Official] {
        let (_root, db) = library();
        let layout = Layout::new(&db.root);
        store(&db, "song", engine);
        let song = db.song("song").unwrap();
        let unknown = original(&db, &song).unwrap_err();
        assert_eq!(unknown.to_string(), "flash_quality_unverifiable");
        save(&db, engine, "song", &[4, 8, 15]);
        let known = original(&db, &song).unwrap();
        save(&db, engine, "same", &[4, 8, 15]);
        save(&db, engine, "other", &[4, 8, 16]);
        let of = |session| fingerprint(engine, &layout, session).unwrap();
        assert_eq!(known.music, of("same"));
        assert_ne!(known.music, of("other"));
        // Only the app's own engine renders kept tokens again.
        let kept = (engine == Engine::Native).then(|| "song".to_owned());
        assert_eq!(known.session, kept);
    }
}

#[test]
fn a_named_song_is_still_known_when_its_session_is_gone() {
    let (_root, db) = library();
    store(&db, "song", Engine::Native);
    let mut song = db.song("song").unwrap();
    song.result_meta.as_mut().unwrap()["flash"]["music"] = json!("m");
    std::fs::remove_dir_all(Layout::new(&db.root).native_sessions()).unwrap();
    let expected = Original {
        music: "m".into(),
        session: None,
    };
    assert_eq!(original(&db, &song).unwrap(), expected);
}

#[test]
fn a_damaged_session_has_no_fingerprint() {
    let (_root, db) = library();
    let layout = Layout::new(&db.root);
    for engine in [Engine::Native, Engine::Official] {
        assert_eq!(fingerprint(engine, &layout, "missing"), None);
        save(&db, engine, "empty", &[]);
        assert_eq!(fingerprint(engine, &layout, "empty"), None);
    }
    save(&db, Engine::Official, "cut", &[1]);
    let folder = layout.sessions().join("versions/cut");
    std::fs::write(folder.join("compute-1.npz"), b"PK").unwrap();
    assert_eq!(fingerprint(Engine::Official, &layout, "cut"), None);
}
