//! Labs: at most one VST 3 effect on a track of the mixer, before everything else in its channel.
//!
//! The whole track goes through the effect once, and the result is a layer that replaces the track
//! like a repair does. A mix only names that layer. What went in and the settings lie next to the
//! layer, where only `apply` writes them. So a mix from an agent, a phone or elsewhere can play a
//! finished result, but never brings or starts an effect.
pub(crate) mod commands;

#[cfg(test)]
mod tests;

use super::{jobs, layer, managed_dir, merge, model::RATE};
use crate::{
    db::parse_json,
    error::{message, Result},
    mastering::{effect::Effect, excerpt},
    runtime::OperationKind,
    state::AppState,
    types::{known_bpm, song_facts, DEFAULT_BPM},
};
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;
use tokio_util::sync::CancellationToken;
use vst3_host_client::Timing;

/// How a layer was made: the audio role that went in, and the effect with its settings.
#[derive(Debug, Deserialize, Serialize, PartialEq)]
pub(crate) struct Origin {
    source: String,
    #[serde(flatten)]
    effect: Effect,
}

/// A layer that an effect was rendered into.
#[derive(Debug, Serialize, PartialEq)]
pub(crate) struct TrackEffect {
    role: String,
    #[serde(flatten)]
    origin: Origin,
}

/// Forget the results that no saved mix or waiting export names and no other result was made from.
/// A chain of results therefore goes one by one.
pub(super) const DELETE_UNUSED: &str = "DELETE FROM stem_layers WHERE effect IS NOT NULL
    AND NOT EXISTS(SELECT 1 FROM stem_mixes m WHERE m.project_id=stem_layers.project_id
        AND instr(m.data,'layer_'||stem_layers.id))
    AND NOT EXISTS(SELECT 1 FROM stem_exports e WHERE e.project_id=stem_layers.project_id
        AND e.status IN ('queued','running') AND instr(e.request,'layer_'||stem_layers.id))
    AND NOT EXISTS(SELECT 1 FROM stem_layers o WHERE o.project_id=stem_layers.project_id
        AND o.effect->>'$.source'='layer_'||stem_layers.id)";

/// Every result in a project, also those only the undo history of the mixer still needs.
fn list(state: &AppState, project_id: &str) -> Result<Vec<TrackEffect>> {
    let con = state.db.lock();
    let mut statement = con.prepare(
        "SELECT id,effect FROM stem_layers WHERE project_id=?1 AND effect IS NOT NULL ORDER BY created_at",
    )?;
    let rows = statement.query_map([project_id], |row| {
        Ok(TrackEffect {
            role: layer::role(&row.get::<_, String>(0)?),
            origin: parse_json(row.get(1)?)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Write the loudest passage of a track into `target`, with its place in the song.
fn passage(
    state: &AppState,
    project_id: &str,
    source: &str,
    target: &Path,
    cancel: &CancellationToken,
) -> Result<Timing> {
    let job = jobs::get(state, project_id)?;
    let mut timing = timing(state, &job)?;
    timing.start += excerpt::cut_loudest(&layer::audio_path(state, &job, source)?, target, cancel)?;
    Ok(timing)
}

/// Send the whole track `source` through `render` and keep the result as a new layer. Like a
/// repair it fails while another job runs, and keeps the media folder from moving meanwhile.
fn apply(
    state: &AppState,
    project_id: &str,
    origin: Origin,
    cancel: &CancellationToken,
    render: impl FnOnce(&Effect, &Path, &Path, Timing) -> Result<()>,
) -> Result<TrackEffect> {
    let _operation = state
        .runtime
        .try_begin(OperationKind::Import)
        .map_err(|_| message("effect_busy"))?;
    let job = jobs::get(state, project_id)?;
    let project = job.complete()?;
    if job.request.preview {
        return Err(message("stem_project_not_ready"));
    }
    let source = layer::audio_path(state, &job, &origin.source)?;
    let staging = layer::LayerStaging::new(state, project.frames * 2)?
        .with_effect(serde_json::to_string(&origin)?);
    let input = staging.temporary("input.wav");
    merge::sum(project, &[source], &input, cancel)?;
    render(
        &origin.effect,
        &input,
        &staging.audio(),
        timing(state, &job)?,
    )?;
    std::fs::remove_file(input)?;
    let name = origin.effect.name.clone();
    let layer = staging.publish(
        state,
        project_id,
        &job.source.id,
        name,
        project.frames,
        cancel,
    )?;
    Ok(TrackEffect {
        role: layer.role,
        origin,
    })
}

/// The tempo of the song and where the project begins in it.
fn timing(state: &AppState, job: &jobs::Job) -> Result<Timing> {
    let first = job.complete()?.source_start_frame;
    Ok(Timing {
        tempo: tempo(state, job.source.song_id.as_deref())?,
        start: first * u64::from(RATE) / u64::from(job.source.audio.rate),
    })
}

/// The tempo of a song, also of one in the trash, because its projects stay usable.
fn tempo(state: &AppState, song_id: Option<&str>) -> Result<f64> {
    let facts: Option<(Option<String>, String)> = state
        .db
        .lock()
        .query_row(
            "SELECT result_meta,params FROM main.songs WHERE id=?1",
            [song_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((result_meta, params)) = facts else {
        return Ok(DEFAULT_BPM);
    };
    let result_meta: Option<Value> = result_meta.map(parse_json).transpose()?;
    let params: Value = parse_json(params)?;
    Ok(known_bpm(song_facts(result_meta.as_ref(), &params)).unwrap_or(DEFAULT_BPM))
}

/// Delete the results that nothing needs once the mixer with its undo history is closed. While a
/// job could still read one, all of them stay until the next start of the app.
fn clean(state: &AppState, project_id: &str) -> Result<()> {
    let unused = state.runtime.remove_stem_project(|| {
        let con = state.db.lock();
        let mut statement =
            con.prepare(&format!("{DELETE_UNUSED} AND project_id=?1 RETURNING id"))?;
        let ids = statement.query_map([project_id], |row| row.get::<_, String>(0))?;
        Ok(ids.collect::<rusqlite::Result<Vec<_>>>()?)
    })?;
    let media = state.db.media()?;
    for id in unused {
        if let Err(error) = std::fs::remove_dir_all(managed_dir(&media, "layers", &id)?) {
            tracing::warn!(%error, %id, "Effect cleanup deferred until startup");
        }
    }
    Ok(())
}
