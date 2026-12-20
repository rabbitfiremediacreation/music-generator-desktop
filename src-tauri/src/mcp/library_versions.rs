//! Other versions of a finished song: Flash quality levels and masters.
use super::{
    confirmation,
    definitions::{confirm, described, id},
    string,
};
use crate::{
    admission,
    error::{message, Result},
    flash::Sampler,
    mastering::{requests, Options},
    mcp::tool,
    renditions,
    state::AppState,
    types::Song,
};
use serde_json::{json, Value};
use std::{collections::BTreeSet, sync::Arc};

/// The public tools of this module.
pub(in crate::mcp) const NAMES: &[&str] = &[
    "rerender_song",
    "master_song",
    "select_song_version",
    "remove_master",
];

/// Run a tool of this module. Returns nothing for the names of other tools.
pub(super) async fn call(name: &str, args: &Value, state: &Arc<AppState>) -> Option<Result<Value>> {
    Some(match name {
        "rerender_song" => rerender(state.clone(), args).await,
        "master_song" => master(state.clone(), args).await,
        "select_song_version" => select(state, args),
        "remove_master" => remove_master(state, args),
        "cancel_rendition" => cancel(args, |id| renditions::cancel(state, id)),
        "cancel_master" => cancel(args, |id| requests::cancel(state, id)),
        _ => return None,
    })
}

/// The jobs that still work on other versions of a song.
pub(super) fn pending(song: &Song) -> Vec<&str> {
    let renditions = song.renditions.iter().filter(|item| item.is_pending());
    let master = song.master.iter().filter(|master| master.is_pending());
    renditions
        .map(|item| item.id.as_str())
        .chain(master.map(|master| master.id.as_str()))
        .collect()
}

/// What playback and export use, in the words of `select_song_version`.
pub(super) fn active(song: &Song) -> Value {
    json!({"steps": song.params["inference_steps"],
        "master": song.listening_path() != song.audio_path()})
}

async fn rerender(state: Arc<AppState>, args: &Value) -> Result<Value> {
    let id = string(args, "id")?.to_owned();
    let steps: u32 = serde_json::from_value(args["steps"].clone())?;
    blocking(move || {
        admission::rerender(&state, &id, steps)?;
        let song = state.db.song(&id)?;
        let rendition = song.renditions.iter().find(|item| item.steps == steps);
        Ok(json!({"id": id, "rendition": rendition}))
    })
    .await
}

async fn master(state: Arc<AppState>, args: &Value) -> Result<Value> {
    let id = string(args, "id")?.to_owned();
    let options: Options = serde_json::from_value(args.clone())?;
    blocking(move || {
        requests::start(&state, &id, options)?;
        Ok(json!({"id": id, "master": state.db.song(&id)?.master}))
    })
    .await
}

/// Keep slow checks of model files away from the threads that answer requests.
async fn blocking(work: impl FnOnce() -> Result<Value> + Send + 'static) -> Result<Value> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| message(error.to_string()))?
}

fn select(state: &AppState, args: &Value) -> Result<Value> {
    let id = string(args, "id")?;
    match args["master"].as_bool() {
        Some(master) => requests::select(state, id, master)?,
        None => renditions::select(state, id, serde_json::from_value(args["steps"].clone())?)?,
    }
    Ok(json!({"id": id, "active_version": active(&state.db.song(id)?)}))
}

fn remove_master(state: &AppState, args: &Value) -> Result<Value> {
    let id = string(args, "id")?;
    let song = state.db.song(id)?;
    let title = song.title.as_deref().unwrap_or(&song.caption);
    let master = song
        .master
        .as_ref()
        .ok_or_else(|| message("The active quality of this song has no master"))?;
    confirmation(
        args,
        &format!("Permanently delete the master of \"{title}\"? The original stays."),
    )?;
    requests::remove(state, id, &master.id)?;
    Ok(json!({"deleted": true, "id": id, "master_id": master.id}))
}

fn cancel(args: &Value, cancel: impl FnOnce(&str) -> Result<bool>) -> Result<Value> {
    let id = string(args, "id")?;
    Ok(json!({"id": id, "cancelled": cancel(id)?}))
}

/// Every step count that is a level of at least one method.
fn steps() -> Value {
    let [midpoint, euler, ab3] =
        [Sampler::Midpoint, Sampler::Euler, Sampler::Ab3].map(renditions::levels);
    let all: BTreeSet<u32> = [midpoint, euler, ab3].into_iter().flatten().collect();
    json!({"enum": all, "description": format!(
        "Standard, high, very high and ultra quality take {midpoint:?} steps. Songs made with params.flash.sampler euler take {euler:?} instead, with ab3 {ab3:?}."
    )})
}

fn rerender_definition() -> Value {
    tool("rerender_song", "Render a finished ACE Music v1 Flash song again in another quality, with the same music and the same song ID. Drafts and songs that continue another one are refused. Returns the queued rendition with its id. Wait with get_song and wait_seconds until completed=true, cancel with cancel_job(target=rendition). The song stays playable and afterwards uses its rendition with the most steps. Start master_song only then, because a master belongs to one quality.", json!({"id": id(), "steps": steps()}), &["id", "steps"], false, false)
}

fn master_definition() -> Value {
    let mut options = described::<Options>();
    options["properties"]["id"] = id();
    tool("master_song", "Master the active quality of a finished song. The original stays unchanged and an earlier master of this quality is replaced once the new one is done. tracks=true needs the installed htdemucs model from list_stem_models and downloads nothing. Returns the queued master with its id. Wait with get_song and wait_seconds until completed=true, cancel with cancel_job(target=master). The song then uses the master. In get_song, master.result holds loudness in LUFS and what the master was made from.", options["properties"].take(), &["id", "tracks"], false, false)
}

fn select_definition() -> Value {
    let mut definition = tool("select_song_version", "Choose what playback and export_file use. Supply either steps for one of the finished renditions, or master to switch between the master (true) and the original (false) of the active quality.", json!({"id": id(), "steps": {"type": "integer", "minimum": 1, "maximum": crate::flash::MAX_STEPS, "description": "The steps of a rendition from get_song with status=done."}, "master": {"type": "boolean"}}), &["id"], false, false);
    definition["inputSchema"]["oneOf"] = json!([{"required": ["steps"]}, {"required": ["master"]}]);
    definition
}

fn remove_definition() -> Value {
    tool("remove_master", "Permanently delete the master of the active quality. The original and its other qualities stay. Cancel a running master first. Omit confirm when the client supports elicitation so the user confirms; otherwise set confirm=true only after the user agreed.", json!({"id": id(), "confirm": confirm()}), &["id"], false, true)
}

pub(super) fn tools() -> [Value; 4] {
    [
        rerender_definition(),
        master_definition(),
        select_definition(),
        remove_definition(),
    ]
}
