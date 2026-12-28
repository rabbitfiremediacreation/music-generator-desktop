use super::{api::Status, layout::Layout, options::Retake, release, service::Engine};
use crate::{
    catalog::{self, Selection},
    db::Database,
    error::{message, Result},
    lora::LoraUse,
    types::Song,
};
use serde::Serialize;
use serde_json::Value;

/// Engine that wrote a stored song.
pub(super) fn engine_of(song: &Song) -> Engine {
    let meta = song.result_meta.as_ref();
    let runtime = meta.and_then(|meta| meta["runtime"].as_str());
    Engine::of_runtime(runtime.unwrap_or_default())
}

/// Session a stored song came from, when its intermediate results still exist.
pub(super) fn session_of(song: &Song, layout: &Layout) -> Option<String> {
    let flash = &song.result_meta.as_ref()?["flash"];
    let session = flash["session_id"].as_str()?;
    let safe = !session.is_empty() && session.bytes().all(|byte| byte.is_ascii_alphanumeric());
    (safe
        && flash["model_revision"] == release::MODEL_REVISION
        && engine_of(song)
            .sessions(layout)
            .join("versions")
            .join(session)
            .join("session.json")
            .is_file())
    .then(|| session.to_owned())
}

/// Check the source of a retake before it enters the queue. `length` is the requested duration.
pub(crate) fn ensure_source(
    db: &Database,
    selection: &Selection,
    retake: &Retake,
    length: f64,
    lora: Option<&LoraUse>,
) -> Result<()> {
    let engine = Engine::of_runtime(&catalog::generation_profile(selection)?.runtime);
    source(db, engine, retake, length, lora).map(|_| ())
}

fn duration(song: &Song) -> f64 {
    let meta = song.result_meta.as_ref();
    meta.and_then(|meta| meta["duration"].as_f64())
        .unwrap_or_default()
}

/// The session a retake continues. Each engine only continues the songs it wrote itself, and
/// what was written with one LoRA at one strength only goes on with the same.
pub(super) fn source(
    db: &Database,
    engine: Engine,
    retake: &Retake,
    length: f64,
    lora: Option<&LoraUse>,
) -> Result<String> {
    let song = db.song(&retake.song_id)?;
    if engine_of(&song) != engine {
        return Err(message("flash_retake_unavailable"));
    }
    let written: Option<LoraUse> = serde_json::from_value(song.params["lora"].clone())?;
    if written.as_ref() != lora {
        return Err(message("flash_lora_changed"));
    }
    let seconds = duration(&song);
    if retake.seconds >= seconds {
        return Err(message("flash_invalid_retake"));
    }
    let source = session_of(&song, &Layout::for_library(db)?);
    if retake.extend {
        if is_draft(&song) {
            return Err(message("flash_retake_unavailable"));
        }
        if !extends(engine) {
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

/// Ways to continue a stored song. Only the engine that wrote it can do so.
#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct Continuation {
    /// Write a new ending from any position. Both engines can do it, also for drafts.
    retake: bool,
    /// Write past the end.
    extend: bool,
}

/// What a finished song still allows with the intermediate results its engine kept.
pub(super) fn continuation(db: &Database, id: &str) -> Result<Continuation> {
    let song = db.song(id)?;
    let retake = song.status == "done" && session_of(&song, &Layout::for_library(db)?).is_some();
    Ok(Continuation {
        retake,
        extend: retake && !is_draft(&song) && extends(engine_of(&song)),
    })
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
                "INSERT INTO main.songs(id,group_id,created_at,status,title,caption,seed,params,result_meta,engine,file)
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
            source(&db, Engine::Native, &retake, 60.0, lora).map_err(|error| error.to_string())
        };
        assert!(check(None).is_ok());
        assert_eq!(
            check(Some(&lora("ab", 0.7))),
            Err("flash_lora_changed".into())
        );
        db.lock()
            .execute(
                "UPDATE main.songs SET params=?1",
                [json!({"lora": {"id": "ab", "scale": 0.7}}).to_string()],
            )
            .unwrap();
        assert!(check(Some(&lora("ab", 0.7))).is_ok());
        for other in [None, Some(lora("ab", 0.8)), Some(lora("cd", 0.7))] {
            assert_eq!(check(other.as_ref()), Err("flash_lora_changed".into()));
        }
    }

    #[test]
    fn a_song_goes_on_only_as_its_engine_and_kept_session_allow() {
        let root = tempfile::tempdir().unwrap();
        let db = Database::open(root.path()).unwrap();
        store(&db, "native", Engine::Native);
        store(&db, "official", Engine::Official);
        let check = |id: &str, engine, extend, length| {
            let retake = Retake {
                song_id: id.into(),
                seconds: 50.0,
                extend,
            };
            source(&db, engine, &retake, length, None).map_err(|error| error.to_string())
        };
        let (native, official) = (Engine::Native, Engine::Official);
        assert_eq!(check("native", native, true, 90.0), Ok("native".into()));
        assert_eq!(
            check("official", official, false, 60.0),
            Ok("official".into())
        );
        for (id, engine, length, error) in [
            ("native", native, 60.0, "flash_invalid_extension"),
            ("official", official, 90.0, "flash_extend_unsupported"),
            ("native", official, 90.0, "flash_retake_unavailable"),
            ("official", native, 90.0, "flash_retake_unavailable"),
        ] {
            assert_eq!(check(id, engine, true, length), Err(error.into()));
        }
        let can = |id: &str| continuation(&db, id).unwrap();
        let ways = |retake, extend| Continuation { retake, extend };
        assert_eq!(can("native"), ways(true, true));
        assert_eq!(can("official"), ways(true, false));
        let draft = |value: bool| {
            db.lock()
                .execute(
                    "UPDATE main.songs SET result_meta=json_set(result_meta,'$.flash.draft',json(?1)) WHERE id='native'",
                    [value.to_string()],
                )
                .unwrap();
        };
        draft(true);
        assert_eq!(can("native"), ways(true, false));
        assert!(check("native", native, true, 90.0).is_err());
        assert!(check("native", native, false, 60.0).is_ok());
        draft(false);
        assert_eq!(can("native"), ways(true, true));
        std::fs::remove_dir_all(Layout::new(&db.root).native_sessions()).unwrap();
        assert_eq!(can("native"), ways(false, false));
        for extend in [true, false] {
            let gone = check("native", native, extend, 90.0);
            assert_eq!(gone, Err("flash_retake_unavailable".into()));
        }
        assert_eq!(can("official"), ways(true, false));
    }
}
