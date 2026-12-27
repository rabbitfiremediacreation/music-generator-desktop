//! Own mastering curves for agents. They name library songs, never files on the disk.
use super::{
    super::{
        library::{confirm, confirmation, id},
        tool,
    },
    string, tasks, value,
};
use crate::{
    error::{message, Result},
    mastering::own_curves::{
        measure::{create as compute, Reference, SONGS},
        store::Entry,
    },
    state::AppState,
};
use serde_json::{json, Value};
use std::sync::Arc;
use tauri::AppHandle;
use uuid::Uuid;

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
    let app = app.clone();
    task.spawn(async move {
        let curve = compute(&state, &name, &references, &cancel, |update| {
            progress.progress(update)
        })
        .await?;
        state.master_curves_changed(&app);
        value(curve)
    });
    Ok(accepted)
}

/// The curve whose id is in `args`.
fn named(state: &AppState, args: &Value) -> Result<Entry> {
    let id = Uuid::parse_str(string(args, "id")?).ok();
    let mut curves = state.db.master_curves()?.into_iter();
    curves
        .find(|curve| Some(curve.id) == id)
        .ok_or_else(|| message("master_curve_unknown"))
}

pub(super) fn rename<R: tauri::Runtime>(
    state: &AppState,
    app: &AppHandle<R>,
    args: &Value,
) -> Result<Value> {
    let curve = named(state, args)?;
    state
        .db
        .rename_master_curve(curve.id, string(args, "name")?)?;
    state.master_curves_changed(app);
    value(named(state, args)?)
}

pub(super) fn delete<R: tauri::Runtime>(
    state: &AppState,
    app: &AppHandle<R>,
    args: &Value,
) -> Result<Value> {
    let Entry { id, name, .. } = named(state, args)?;
    confirmation(
        args,
        &format!(
            "Permanently delete the own curve \"{name}\"? Finished and queued masters keep it."
        ),
    )?;
    state.db.delete_master_curve(id)?;
    state.master_curves_changed(app);
    Ok(json!({"deleted": true, "id": id}))
}

fn name() -> Value {
    json!({"type": "string", "minLength": 1, "maxLength": 60})
}

pub(super) fn tools() -> [Value; 4] {
    [
        tool("list_master_curves", "List the own curves (German \"Eigene Kurven\"), the target curves for mastering that were computed from songs, each with id, name and width. With width=true a master also follows how wide those songs are, within the limits of the preset; curves from older versions have width=false. Pass the id to master_song as curve={id}.", json!({}), &[], true, false),
        tool("create_master_curve", "Compute a target curve of the tonal balance and the stereo width from finished library songs and store it under a new name on this device. Every song counts the same in the curve, however loud or long it is; the width is the median of the songs. Only curve and width are kept, not which songs it came from. Files outside the library can only be added in the desktop app. Returns operation_id; the result holds id, name and width of the curve.", json!({
            "name": name(),
            "song_ids": {"type": "array", "items": {"type": "string", "minLength": 1}, "minItems": SONGS.start(), "maxItems": SONGS.end(), "uniqueItems": true}
        }), &["name", "song_ids"], false, false),
        tool("rename_master_curve", "Give an own curve from list_master_curves another name. Its id and values stay, so do all masters made with it. A name that another curve has is refused.", json!({"id": id(), "name": name()}), &["id", "name"], false, false),
        tool("delete_master_curve", "Permanently delete an own curve from list_master_curves. Finished and queued masters keep its values, new ones can no longer choose it. Omit confirm when the client supports elicitation so the user confirms; otherwise set confirm=true only after the user agreed.", json!({"id": id(), "confirm": confirm()}), &["id"], false, true),
    ]
}
