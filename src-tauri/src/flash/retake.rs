use super::{api::Status, layout::Layout, options::Retake, release, service::Engine};
use crate::{
    db::Database,
    error::{message, Result},
    lora::LoraUse,
    types::Song,
};
use serde_json::Value;

/// Session a stored song came from and the engine that keeps it, when its intermediate
/// results still exist.
fn session_of(song: &Song, layout: &Layout) -> Option<(String, Engine)> {
    let meta = song.result_meta.as_ref()?;
    let flash = &meta["flash"];
    let engine = Engine::of_runtime(meta["runtime"].as_str().unwrap_or_default());
    let session = flash["session_id"].as_str()?;
    let safe = !session.is_empty() && session.bytes().all(|byte| byte.is_ascii_alphanumeric());
    (safe
        && flash["model_revision"] == release::MODEL_REVISION
        && engine
            .sessions(layout)
            .join("versions")
            .join(session)
            .join("session.json")
            .is_file())
    .then(|| (session.to_owned(), engine))
}

/// Check the source of a retake before it enters the queue. `length` is the requested duration.
pub(crate) fn ensure_source(
    db: &Database,
    retake: &Retake,
    length: f64,
    lora: Option<&LoraUse>,
) -> Result<()> {
    source(db, retake, length, lora).map(|_| ())
}

fn duration(song: &Song) -> f64 {
    let meta = song.result_meta.as_ref();
    meta.and_then(|meta| meta["duration"].as_f64())
        .unwrap_or_default()
}

/// The session a retake continues and the engine that keeps it. What was written with one LoRA
/// at one strength only goes on with the same.
pub(super) fn source(
    db: &Database,
    retake: &Retake,
    length: f64,
    lora: Option<&LoraUse>,
) -> Result<(String, Engine)> {
    let song = db.song(&retake.song_id)?;
    let written: Option<LoraUse> = serde_json::from_value(song.params["lora"].clone())?;
    if written.as_ref() != lora {
        return Err(message("flash_lora_changed"));
    }
    let seconds = duration(&song);
    if retake.seconds >= seconds {
        return Err(message("flash_invalid_retake"));
    }
    let source = session_of(&song, &Layout::new(&db.root));
    if retake.extend {
        if is_draft(&song) {
            return Err(message("flash_retake_unavailable"));
        }
        if source.as_ref().is_some_and(|(_, engine)| !extends(*engine)) {
            return Err(message("flash_extend_unsupported"));
        }
        if length <= seconds {
            return Err(message("flash_invalid_extension"));
        }
    }
    source.ok_or_else(|| message("flash_retake_unavailable"))
}

/// A draft may have been stopped before its music was written.
fn is_draft(song: &Song) -> bool {
    let meta = song.result_meta.as_ref();
    meta.is_some_and(|meta| meta["flash"]["draft"] == true)
}

/// The publisher's service cannot write past the end of a song.
fn extends(engine: Engine) -> bool {
    engine == Engine::Native
}

/// Whether a stored song can be extended: its engine can do it and kept what that needs.
pub(super) fn is_extendable(db: &Database, id: &str) -> Result<bool> {
    let song = db.song(id)?;
    let source = session_of(&song, &Layout::new(&db.root));
    let finished = song.status == "done" && !is_draft(&song);
    Ok(finished && source.is_some_and(|(_, engine)| extends(engine)))
}

/// A session the service can still finish, as opposed to one that has to be generated again.
pub(super) fn is_resumable(status: Status) -> bool {
    !matches!(status, Status::Failed | Status::Unknown)
}

pub(super) fn requested(params: &Value) -> Option<Retake> {
    serde_json::from_value(params["flash"]["retake"].clone()).ok()
}

#[cfg(test)]
pub(super) mod tests {
    use super::{super::generation::tests::wav, *};
    use rusqlite::params;
    use serde_json::json;

    /// A finished song of 60 s in the library and its files in the folder of its engine.
    pub(in crate::flash) fn store(db: &Database, id: &str, engine: Engine) {
        let meta = json!({"runtime": engine.name(),
            "flash": {"session_id": id, "model_revision": release::MODEL_REVISION}});
        let file = format!("{id}.wav");
        let songs = db.root.join("songs");
        std::fs::create_dir_all(&songs).unwrap();
        std::fs::write(songs.join(&file), wav(60 * 48_000)).unwrap();
        db.lock()
            .execute(
                "INSERT INTO songs(id,group_id,created_at,status,title,caption,seed,params,result_meta,engine,file)
                 VALUES(?1,'group','2026-01-01','done','Harbour','piano',7,'{}',?2,'ace-music-flash',?3)",
                params![id, meta.to_string(), file],
            )
            .unwrap();
        let folder = engine.sessions(&Layout::new(&db.root)).join("versions");
        std::fs::create_dir_all(folder.join(id)).unwrap();
        std::fs::write(folder.join(id).join("session.json"), "{}").unwrap();
    }

    #[test]
    fn a_song_goes_on_only_with_the_lora_it_was_written_with() {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        store(&db, "song", Engine::Native);
        let lora = |id: &str, scale: f64| -> LoraUse {
            serde_json::from_value(json!({"id": id, "scale": scale})).unwrap()
        };
        let retake = Retake {
            song_id: "song".into(),
            seconds: 50.0,
            extend: false,
        };
        let check = |lora: Option<&LoraUse>| {
            ensure_source(&db, &retake, 60.0, lora).map_err(|error| error.to_string())
        };
        assert!(check(None).is_ok());
        assert_eq!(
            check(Some(&lora("ab", 0.7))),
            Err("flash_lora_changed".into())
        );
        db.lock()
            .execute(
                "UPDATE songs SET params=?1",
                [json!({"lora": {"id": "ab", "scale": 0.7}}).to_string()],
            )
            .unwrap();
        assert!(check(Some(&lora("ab", 0.7))).is_ok());
        for other in [None, Some(lora("ab", 0.8)), Some(lora("cd", 0.7))] {
            assert_eq!(check(other.as_ref()), Err("flash_lora_changed".into()));
        }
    }

    #[test]
    fn only_songs_the_native_engine_still_has_can_be_extended() {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        store(&db, "native", Engine::Native);
        store(&db, "official", Engine::Official);
        let check = |id: &str, extend, length| {
            let retake = Retake {
                song_id: id.into(),
                seconds: 50.0,
                extend,
            };
            let source = source(&db, &retake, length, None).map_err(|error| error.to_string());
            source.map(|(_, engine)| engine)
        };
        assert_eq!(check("native", true, 90.0), Ok(Engine::Native));
        assert_eq!(check("official", false, 60.0), Ok(Engine::Official));
        for (id, length, error) in [
            ("native", 60.0, "flash_invalid_extension"),
            ("official", 90.0, "flash_extend_unsupported"),
        ] {
            assert_eq!(check(id, true, length), Err(error.into()));
        }
        assert!(is_extendable(&db, "native").unwrap());
        assert!(!is_extendable(&db, "official").unwrap());
        let draft = |value: bool| {
            db.lock()
                .execute(
                    "UPDATE songs SET result_meta=json_set(result_meta,'$.flash.draft',json(?1)) WHERE id='native'",
                    [value.to_string()],
                )
                .unwrap();
        };
        draft(true);
        assert!(!is_extendable(&db, "native").unwrap());
        assert!(check("native", true, 90.0).is_err());
        draft(false);
        assert!(is_extendable(&db, "native").unwrap());
        std::fs::remove_dir_all(Layout::new(&db.root).native_sessions()).unwrap();
        assert!(!is_extendable(&db, "native").unwrap());
        let gone = check("native", true, 90.0);
        assert_eq!(gone, Err("flash_retake_unavailable".into()));
    }
}
