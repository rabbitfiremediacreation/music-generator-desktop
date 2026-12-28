//! A library with finished songs and stored recordings, without engines or models.

use crate::{
    db::Database,
    stems::wave::{header, WaveFormat},
};
use serde_json::{json, Value};
use std::path::PathBuf;

pub(crate) struct Library {
    pub(crate) db: Database,
    pub(crate) root: tempfile::TempDir,
}

pub(crate) fn ace_selection() -> Value {
    json!({
        "provider": "ace-step", "synthesis": "acestep-v15-turbo-Q8_0.gguf",
        "language": "acestep-5Hz-lm-1.7B-Q8_0.gguf",
    })
}

fn wav(sample: u8) -> Vec<u8> {
    let mut wav = Vec::new();
    header(&mut wav, WaveFormat::Pcm16, 48_000, 48_000, 2).unwrap();
    wav.resize(wav.len() + 48_000 * 4, sample);
    wav
}

impl Library {
    pub(crate) fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        std::fs::create_dir_all(db.settings().unwrap().songs_dir).unwrap();
        Self { db, root }
    }

    /// Store a finished song with a short recording, as an engine or an older app version left it.
    pub(crate) fn song(&self, id: &str, engine: Option<&str>, params: &Value, meta: &Value) {
        let file = format!("{id}.wav");
        let songs = PathBuf::from(self.db.settings().unwrap().songs_dir);
        std::fs::write(songs.join(&file), wav(id.len() as u8)).unwrap();
        self.db
            .lock()
            .execute(
                "INSERT INTO main.songs(id,group_id,created_at,status,title,caption,seed,params,result_meta,engine,file)
                VALUES(?1,?1,'2026-01-01','done','Private title','Private caption',1,?2,?3,?4,?5)",
                rusqlite::params![id, params.to_string(), meta.to_string(), engine, file],
            )
            .unwrap();
    }

    /// Store a Flash song and return the origin its remixes should have.
    pub(crate) fn flash(&self, id: &str) -> Value {
        let selection = json!({"provider": "ace-music-flash", "synthesis": "ace-music-flash-mlx-4bit", "language": ""});
        let usage = json!({"text": "Recorded terms", "source_urls": ["https://example.org/terms"]});
        let mut recorded = usage.clone();
        recorded["note"] = json!("Private note");
        self.song(
            id,
            Some("ace-music-flash"),
            &json!({"model_selection": selection, "lyrics": "Private lyrics", "duration": 1}),
            &json!({"output_usage": recorded, "duration": 1}),
        );
        json!({"engine": "ace-music-flash", "model_selection": selection, "output_usage": usage})
    }

    /// Store a recording the user picked as a file and return its ID.
    pub(crate) fn upload(&self) -> String {
        let name = "picked.wav".to_owned();
        let audio =
            crate::reference_audio::stage_remix_upload(self.root.path(), name, &wav(99)).unwrap();
        serde_json::to_value(audio).unwrap()["id"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    /// Queue a remix and mark it as finished, so that the next one can build on it.
    pub(crate) fn remix(&self, mode: &str, source: &str) -> String {
        let id = self.queue(&json!({
            "model_selection": ace_selection(), "prompt": "Funk",
            "remix": {"mode": mode, "source_song_id": source},
        }));
        self.db
            .lock()
            .execute(
                "UPDATE main.songs SET status='done',engine='acestep_cpp',file=?2 WHERE id=?1",
                [&id, &format!("{source}.wav")],
            )
            .unwrap();
        id
    }

    pub(crate) fn queue(&self, request: &Value) -> String {
        let request = serde_json::from_value(request.clone()).unwrap();
        self.db.enqueue(&request).unwrap().remove(0)
    }

    pub(crate) fn delete(&self, id: &str) {
        let deleted = self
            .db
            .lock()
            .execute("DELETE FROM main.songs WHERE id=?1", [id]);
        assert_eq!(deleted.unwrap(), 1);
    }

    pub(crate) fn origin(&self, id: &str) -> Value {
        self.db.song(id).unwrap().params["remix"]["origin"].clone()
    }
}
