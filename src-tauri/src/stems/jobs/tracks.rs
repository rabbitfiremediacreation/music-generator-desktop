//! Raw tracks of a whole recording for mastering, without a project in the library.
use super::{check, inference::Inference, model, render, Project, Quality, Recording, Request};
use crate::{
    error::{message, Error, Result},
    media_folder::MediaFolder,
    state::AppState,
    stems::{engine, file, managed_dir, mix::verify_wave, source::Source},
    verification::hash_file_with_progress,
};
use rusqlite::params;
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

const MODEL: &str = "htdemucs";

/// Check that a recording could be separated without installing anything first.
pub(crate) fn ensure_available(state: &AppState) -> Result<()> {
    if !engine::installed(state) {
        return Err(message("stem_engine_missing"));
    }
    model::active_pin(state, MODEL).map(drop)
}

/// Rate and length of the recording the tracks belong to.
type Shape = (u32, u64);

/// Take over the tracks of a project that holds exactly this audio file from start to end.
/// They get a folder of their own in `work`, so the project may be deleted at any time.
pub(crate) async fn from_project(
    state: &AppState,
    song: &str,
    source: &Path,
    shape: Shape,
    work: &Path,
    cancel: &CancellationToken,
) -> Result<Option<PathBuf>> {
    let projects = complete_projects(state, song)?;
    if projects.is_empty() {
        return Ok(None);
    }
    let media = state.db.media()?;
    let hash = hash_file_with_progress(source, cancel, |_, _| {}).await?;
    for (id, _) in projects
        .into_iter()
        .filter(|(_, source)| source.hash == hash)
    {
        let folder = work.join(&id);
        if link(&media, &id, &folder).is_ok() && usable(&folder, shape, cancel).await? {
            return Ok(Some(folder));
        }
    }
    Ok(None)
}

/// Share the files with the project instead of storing them twice, if the disk allows it.
fn link(media: &MediaFolder, project: &str, folder: &Path) -> Result<()> {
    let project = managed_dir(media, "projects", project)?;
    std::fs::create_dir(folder)?;
    for role in model::get(MODEL)?.roles {
        let name = format!("{role}.wav");
        let (from, to) = (file(&project, &name)?, folder.join(name));
        std::fs::hard_link(&from, &to).or_else(|_| std::fs::copy(&from, &to).map(drop))?;
    }
    Ok(())
}

/// Whether the folder holds every track of a recording, readable from start to end.
pub(crate) async fn usable(
    folder: &Path,
    (rate, frames): Shape,
    cancel: &CancellationToken,
) -> Result<bool> {
    let frames = (frames * u64::from(model::RATE)).div_ceil(u64::from(rate));
    let (folder, cancel) = (folder.to_owned(), cancel.clone());
    let checked = tokio::task::spawn_blocking(move || {
        model::get(MODEL)?.roles.iter().try_for_each(|role| {
            let track = file(&folder, &format!("{role}.wav"))?;
            verify_wave(&track, frames, &cancel).map(drop)
        })
    })
    .await
    .map_err(|error| message(error.to_string()))?;
    match checked {
        Err(Error::Cancelled) => Err(Error::Cancelled),
        checked => Ok(checked.is_ok()),
    }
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
    audio: &Path,
    (rate, frames): Shape,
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
