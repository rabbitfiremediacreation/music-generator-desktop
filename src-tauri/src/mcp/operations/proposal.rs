//! What the app proposes for the separated tracks of a master, as in the mastering dialog.
use super::{
    super::library::{described, id},
    string, tasks, value,
};
use crate::{
    error::Result,
    mastering::{dynamic_eq::commands as dynamic_eq, song_tracks::proposals, Options},
    state::AppState,
};
use serde_json::{json, Value};
use std::sync::Arc;
use tauri::AppHandle;

/// The options of a master that a proposal depends on.
const OPTIONS: [&str; 4] = ["preset", "style", "curve", "style_amount"];

pub(super) fn start<R: tauri::Runtime>(
    state: Arc<AppState>,
    app: &AppHandle<R>,
    mut args: Value,
) -> Result<Value> {
    let id = string(&args, "id")?.to_owned();
    args["tracks"] = true.into();
    let options: Options = serde_json::from_value(args)?;
    let cancel = state.runtime.cancellation();
    let task = tasks::for_app(app).begin("propose_master", cancel.clone())?;
    let accepted = task.accepted();
    task.spawn(async move {
        let mut proposal = value(proposals(&state, &id, options, cancel.clone()).await?)?;
        proposal["dynamic_eq"] = value(dynamic_eq::proposal(&state, &id, true, cancel).await?)?;
        Ok(proposal)
    });
    Ok(accepted)
}

pub(super) fn tool() -> Value {
    let mut options = described::<Options>();
    let mut properties = json!({"id": id()});
    for name in OPTIONS {
        properties[name] = options["properties"][name].take();
    }
    super::super::tool("propose_master", "Measure the separated tracks of a finished song and propose compressor, equalizer and transients for each, like \"Treat tracks\" (German \"Spuren bearbeiten\") in the mastering dialog. It only uses tracks that already exist, never separates or downloads anything and changes no song. Returns operation_id; the result holds treatment, style and dynamic_eq. Pass treatment, unchanged or adjusted, to master_song with tracks=true and the same preset, style or curve and style_amount. Tracks missing in treatment are silent. treatment=null means that the song has no separated tracks yet: then call master_song with tracks=true and without treatment, which separates them and follows the proposal by itself; master.result.treatment in get_song shows the values. style is the one you passed or, without it, the one the app detects from the song; it is null with curve. dynamic_eq holds bands of the dynamic equalizer (\"Dynamic EQ\", German \"Dynamischer EQ\") for ranges that now and then get too loud, on vocals and other or, without separated tracks, on song. Empty lists mean that nothing sticks out. The app never uses these bands by itself: pass dynamic_eq to master_song only if the user wants them.", properties, &["id"], true, false)
}
