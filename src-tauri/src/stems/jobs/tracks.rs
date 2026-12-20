//! Raw tracks of a whole recording for mastering, without a project in the library.
use super::{check, inference::Inference, model, render, Project, Quality, Recording, Request};
use crate::{
    error::{message, Error, Result},
    state::AppState,
    stems::{file, managed_dir, source::Source},
    verification::hash_file_with_progress,
};
use rusqlite::params;
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

const MODEL: &str = "htdemucs";

/// The folder of a project that holds every track of exactly this audio file from start to end.
pub(crate) async fn existing(
    state: &AppState,
    song: &str,
    audio: &Path,
    cancel: &CancellationToken,
) -> Result<Option<PathBuf>> {
    let projects = complete_projects(state, song)?;
    if projects.is_empty() {
        return Ok(None);
    }
    let hash = hash_file_with_progress(audio, cancel, |_, _| {}).await?;
    let roles = model::get(MODEL)?.roles;
    Ok(projects
        .into_iter()
        .filter(|(_, source)| source.hash == hash)
        .filter_map(|(id, _)| managed_dir(&state.db.root, "projects", &id).ok())
        .find(|folder| {
            roles
                .iter()
                .all(|role| file(folder, &format!("{role}.wav")).is_ok())
        }))
}

fn complete_projects(state: &AppState, song: &str) -> Result<Vec<(String, Source)>> {
    let con = state.db.lock();
    let mut query = con.prepare(
        "SELECT j.id,s.data,j.result FROM stem_jobs j JOIN stem_sources s ON s.id=j.source_id
         WHERE s.song_id=?1 AND j.status='done' AND json_extract(j.request,'$.pin.model')=?2
         ORDER BY j.created_at DESC,j.rowid DESC",
    )?;
    let rows = query.query_map(params![song, MODEL], |row| {
        let source: Source = crate::db::parse_json(row.get(1)?)?;
        let project: Project = crate::db::parse_json(row.get(2)?)?;
        Ok((row.get(0)?, source, project))
    })?;
    let projects = rows.collect::<rusqlite::Result<Vec<(String, _, _)>>>()?;
    Ok(projects
        .into_iter()
        .filter(|(_, source, project)| project.source_frames == source.audio.frames)
        .map(|(id, source, _)| (id, source))
        .collect())
}

/// Separate a WAV file with the standard settings into the empty `folder`.
pub(crate) async fn separate(
    state: &AppState,
    (audio, rate, frames): (&Path, u32, u64),
    folder: &Path,
    cancel: &CancellationToken,
) -> Result<()> {
    let request = Request {
        source_id: String::new(),
        pin: model::active_pin(state, MODEL)?,
        name: MODEL.into(),
        folder_id: None,
        start: 0.0,
        end: None,
        quality: Quality::Standard,
        overlap: 0.25,
        inference: Inference {
            engine: Some(state.db.settings()?.stem_engine),
            ..Inference::default()
        },
        outputs: model::get(MODEL)?
            .roles
            .iter()
            .copied()
            .map(String::from)
            .collect(),
        preview: false,
    };
    let range = check(state, &request, rate, frames)?;
    let input = Recording {
        path: audio,
        rate,
        range: &range,
    };
    render(state, &request, input, folder, cancel, &|_| {}).await?;
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    std::fs::remove_file(folder.join("original.wav")).map_err(|_| message("stem_output_invalid"))
}
