use crate::{
    db::Database,
    stems::wave::{header, WaveFormat},
};
use serde_json::{json, Value};

const ACE: &str = "acestep-v15-turbo-Q8_0.gguf";
const LANGUAGE: &str = "acestep-5Hz-lm-1.7B-Q8_0.gguf";

struct Library {
    db: Database,
    _root: tempfile::TempDir,
}

impl Library {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        std::fs::create_dir_all(db.settings().unwrap().songs_dir).unwrap();
        Self { db, _root: root }
    }

    /// Store a finished song with a short recording, as an engine or an older app version left it.
    fn song(&self, id: &str, engine: Option<&str>, params: &Value, meta: &Value) {
        let file = format!("{id}.wav");
        let songs = std::path::PathBuf::from(self.db.settings().unwrap().songs_dir);
        let mut wav = Vec::new();
        header(&mut wav, WaveFormat::Pcm16, 48_000, 48_000, 2).unwrap();
        wav.resize(wav.len() + 48_000 * 4, 3);
        std::fs::write(songs.join(&file), wav).unwrap();
        self.db
            .lock()
            .execute(
                "INSERT INTO songs(id,group_id,created_at,status,title,caption,seed,params,result_meta,engine,file)
                VALUES(?1,?1,'2026-01-01','done','Private title','Private caption',1,?2,?3,?4,?5)",
                rusqlite::params![id, params.to_string(), meta.to_string(), engine, file],
            )
            .unwrap();
    }

    fn flash(&self, id: &str) -> Value {
        let selection = json!({"provider": "ace-music-flash", "synthesis": "ace-music-flash-mlx-4bit", "language": ""});
        let usage = json!({"text": "Recorded terms", "source_urls": ["https://example.org/terms"]});
        self.song(
            id,
            Some("ace-music-flash"),
            &json!({"model_selection": selection, "lyrics": "Private lyrics", "duration": 1}),
            &json!({"output_usage": usage, "duration": 1}),
        );
        json!({"engine": "ace-music-flash", "model_selection": selection, "output_usage": usage})
    }

    /// Queue a remix and mark it as finished, so that the next one can build on it.
    fn remix(&self, mode: &str, source: &str) -> String {
        let id = self.queue(&json!({
            "model_selection": {"provider": "ace-step", "synthesis": ACE, "language": LANGUAGE},
            "remix": {"mode": mode, "source_song_id": source}, "prompt": "Funk",
        }));
        self.db
            .lock()
            .execute(
                "UPDATE songs SET status='done',engine='acestep_cpp',file=?2 WHERE id=?1",
                [&id, &format!("{source}.wav")],
            )
            .unwrap();
        id
    }

    fn queue(&self, request: &Value) -> String {
        let request = serde_json::from_value(request.clone()).unwrap();
        self.db.enqueue(&request).unwrap().remove(0)
    }

    fn delete(&self, id: &str) {
        let deleted = self
            .db
            .lock()
            .execute("DELETE FROM songs WHERE id=?1", [id]);
        assert_eq!(deleted.unwrap(), 1);
    }

    fn origin(&self, id: &str) -> Value {
        self.db.song(id).unwrap().params["remix"]["origin"].clone()
    }
}

#[test]
fn remixes_and_extensions_keep_the_source_model_and_its_terms_after_it_was_deleted() {
    for mode in ["extend", "cover"] {
        let library = Library::new();
        let origin = library.flash("source");
        let id = library.remix(mode, "source");
        library.delete("source");
        assert_eq!(library.origin(&id), origin, "{mode}");
        let params = library.db.song(&id).unwrap().params.to_string();
        assert!(!params.contains("Private"), "{params}");
    }
}

#[test]
fn a_chain_names_the_model_at_its_beginning_and_a_repeated_job_keeps_it() {
    let library = Library::new();
    let origin = library.flash("source");
    let first = library.remix("extend", "source");
    let second = library.remix("extend", &first);
    library.delete("source");
    library.delete(&first);
    assert_eq!(library.origin(&second), origin);
    let repeated = library.queue(&library.db.song(&second).unwrap().params);
    assert_eq!(library.origin(&repeated), origin);
}

#[test]
fn older_remixes_are_completed_while_every_source_still_exists() {
    let library = Library::new();
    let origin = library.flash("source");
    for (id, source) in [("first", "source"), ("second", "first")] {
        library.song(
            id,
            Some("acestep_cpp"),
            &json!({"remix": {"mode": "extend", "source_song_id": source}}),
            &json!({}),
        );
    }
    assert_eq!(library.origin("second"), origin);
    let built_on_older = library.remix("cover", "second");
    library.delete("source");
    assert_eq!(library.origin("second"), Value::Null);
    assert_eq!(library.origin(&built_on_older), origin);
}

#[test]
fn songs_without_a_model_of_their_own_and_ace_step_sources_add_nothing() {
    let library = Library::new();
    library.song("imported", None, &json!({}), &json!({}));
    library.song("older-ace", Some("acestep_cpp"), &json!({}), &json!({}));
    library.song(
        "ace",
        Some("acestep_cpp"),
        &json!({"model_selection": {"provider": "ace-step", "synthesis": ACE, "language": LANGUAGE}}),
        &json!({"output_usage": {"text": "ACE terms"}}),
    );
    for source in ["imported", "older-ace", "ace"] {
        assert_eq!(library.origin(source), Value::Null, "{source}");
        let id = library.remix("extend", source);
        assert_eq!(library.origin(&id), Value::Null, "{source}");
    }
}

#[test]
fn sources_that_refer_to_each_other_do_not_block_the_library() {
    let library = Library::new();
    for (id, source) in [("a", "b"), ("b", "a")] {
        let params = json!({"remix": {"mode": "cover", "source_song_id": source}});
        library.song(id, Some("acestep_cpp"), &params, &json!({}));
    }
    assert_eq!(library.origin("a"), Value::Null);
}
