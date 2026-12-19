//! Render a finished song again with another number of steps and keep both results.
use super::{output, progress::render_percent};
use crate::{
    engine::progress::Progress,
    error::{Error, Result},
    renditions,
    runtime::Operation,
    state::AppState,
};
use serde_json::json;
use std::path::Path;

/// Run one queued rendition. The song itself stays playable and unchanged until it is finished.
pub(super) async fn run(
    state: &AppState,
    id: &str,
    operation: &Operation,
    report: impl Fn(Progress, u8),
) {
    let result = render(state, id, operation, &report).await;
    // A closing app keeps the job; the restored queue continues it.
    if result.is_err() && state.runtime.is_shutdown() {
        return;
    }
    crate::flash::finished(&state.db.root, id);
    match result {
        Ok(()) => report(Progress::new("complete"), 100),
        Err(error) => {
            let _ = state.db.fail_rendition(id, &error);
        }
    }
}

async fn render(
    state: &AppState,
    id: &str,
    operation: &Operation,
    report: &impl Fn(Progress, u8),
) -> Result<()> {
    let cancel = operation.cancellation();
    let (song, steps) = state.db.rendition(id)?;
    let mut params = song.params.clone();
    params["inference_steps"] = json!(steps);
    let mut settings = state.db.settings()?;
    let selection = crate::admission::profile_for_song(&settings, &params)?;
    selection.apply(&mut settings)?;
    crate::admission::validate_saved_profile(&selection, &params)?;
    let (bytes, extension, mut meta) = state
        .generate(operation, &settings, &selection, &params, |progress| {
            let percent = render_percent(&progress, 1, 1, false);
            report(progress, percent)
        })
        .await?;
    renditions::ensure_same_music(&song, &meta)?;
    report(Progress::new("saving"), 98);
    crate::audio_provenance::capture(&mut meta, &selection, &params);
    let provenance = crate::audio_provenance::comment(&meta);
    let folder = Path::new(&settings.songs_dir);
    let file = output::save(
        folder,
        id,
        &extension,
        bytes,
        &cancel,
        provenance.as_deref(),
    )
    .await?;
    let stored = state.db.finish_rendition(id, &file, &meta);
    if !matches!(stored, Ok(true)) {
        let _ = tokio::fs::remove_file(folder.join(&file)).await;
    }
    if !stored? {
        return Err(Error::Cancelled);
    }
    Ok(())
}
