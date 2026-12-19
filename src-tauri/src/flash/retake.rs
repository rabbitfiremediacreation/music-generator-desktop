use super::{api::Status, layout::Layout, options::Retake, release, service::Engine};
use crate::{
    db::Database,
    error::{message, Result},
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

/// Check the source of a retake before it enters the queue.
pub(crate) fn ensure_source(db: &Database, retake: &Retake) -> Result<()> {
    source(db, retake).map(|_| ())
}

/// The session a retake continues and the engine that keeps it.
pub(super) fn source(db: &Database, retake: &Retake) -> Result<(String, Engine)> {
    let song = db.song(&retake.song_id)?;
    let seconds = song
        .result_meta
        .as_ref()
        .and_then(|meta| meta["duration"].as_f64())
        .unwrap_or_default();
    if retake.seconds >= seconds {
        return Err(message("flash_invalid_retake"));
    }
    session_of(&song, &Layout::new(&db.root)).ok_or_else(|| message("flash_retake_unavailable"))
}

/// A session the service can still finish, as opposed to one that has to be generated again.
pub(super) fn is_resumable(status: Status) -> bool {
    !matches!(status, Status::Failed | Status::Unknown)
}

pub(super) fn requested(params: &Value) -> Option<Retake> {
    serde_json::from_value(params["flash"]["retake"].clone()).ok()
}
