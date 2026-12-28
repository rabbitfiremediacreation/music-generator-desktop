use super::{jobs, layer, mix};
use crate::{
    error::{message, Result},
    runtime::OperationKind,
    state::AppState,
};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

#[derive(Deserialize)]
pub struct Request {
    pub name: String,
    pub sources: Vec<String>,
}

/// Sum explicitly selected aligned audio into a layer that can be saved in a mix.
pub fn tracks(state: &AppState, id: &str, request: Request) -> Result<layer::Layer> {
    let operation = state.runtime.try_begin(OperationKind::Import)?;
    let cancel = operation.cancellation();
    let job = jobs::get(state, id)?;
    let project = job.complete()?;
    let name = request.name.trim();
    if job.request.preview
        || name.is_empty()
        || name.chars().count() > 80
        || request.sources.is_empty()
        || request.sources.len() > mix::track_limit(project)
        || request.sources.iter().any(|role| role == "original")
    {
        return Err(message("stem_merge_invalid"));
    }
    let paths = request
        .sources
        .iter()
        .map(|role| layer::audio_path(state, &job, role))
        .collect::<Result<Vec<_>>>()?;
    let staging = layer::LayerStaging::new(state, project.frames)?;
    sum(project, &paths, &staging.audio(), &cancel)?;
    staging.publish(
        state,
        id,
        &job.source.id,
        name.into(),
        project.frames,
        &cancel,
    )
}

/// Write the sum of aligned files as stereo with the full length of the project. A single file only
/// takes on that format.
pub(super) fn sum(
    project: &jobs::Project,
    paths: &[PathBuf],
    target: &Path,
    cancel: &CancellationToken,
) -> Result<()> {
    let tracks = paths
        .iter()
        .map(|path| mix::RenderTrack {
            path,
            controls: None,
        })
        .collect::<Vec<_>>();
    mix::Render {
        tracks: &tracks,
        frames: project.frames,
        first: 0,
        end: project.frames,
        prefix: 0,
        mix: &mix::Mix::defaults(project),
        master: false,
        format: mix::WaveFormat::Float32,
    }
    .write(target, cancel, |_| {})?;
    Ok(())
}
