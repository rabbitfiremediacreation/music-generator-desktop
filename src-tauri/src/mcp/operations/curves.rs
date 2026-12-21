//! Own mastering curves for agents. They name library songs, never files on the disk.
use super::{super::tool, string, tasks, value};
use crate::{
    error::Result,
    mastering::own_curves::measure::{create as compute, Reference, SONGS},
    state::AppState,
};
use serde_json::{json, Value};
use std::sync::Arc;
use tauri::AppHandle;

pub(super) fn list(state: &AppState) -> Result<Value> {
    Ok(json!({"curves": state.db.master_curves()?}))
}

pub(super) fn create<R: tauri::Runtime>(
    state: Arc<AppState>,
    app: &AppHandle<R>,
    args: Value,
) -> Result<Value> {
    let name = string(&args, "name")?.to_owned();
    let songs: Vec<String> = serde_json::from_value(args["song_ids"].clone())?;
    let references: Vec<_> = songs.into_iter().map(Reference::Song).collect();
    let cancel = state.runtime.cancellation();
    let task = tasks::for_app(app).begin("create_master_curve", cancel.clone())?;
    let accepted = task.accepted();
    let progress = task.clone();
    task.spawn(async move {
        let curve = compute(&state, &name, &references, &cancel, |update| {
            progress.progress(update)
        })
        .await?;
        value(curve)
    });
    Ok(accepted)
}

pub(super) fn tools() -> [Value; 2] {
    [
        tool("list_master_curves", "List the target curves for mastering that were computed from songs, each with id and name. Pass the id to master_song as curve={id}.", json!({}), &[], true, false),
        tool("create_master_curve", "Compute a target curve of the tonal balance from finished library songs and store it under a new name on this device. Every song counts the same, however loud or long it is. Only the curve is kept, not which songs it came from. Files outside the library can only be added in the desktop app. Returns operation_id; the result holds id and name of the curve.", json!({
            "name": {"type": "string", "minLength": 1, "maxLength": 60},
            "song_ids": {"type": "array", "items": {"type": "string", "minLength": 1}, "minItems": SONGS.start(), "maxItems": SONGS.end(), "uniqueItems": true}
        }), &["name", "song_ids"], false, false),
    ]
}
