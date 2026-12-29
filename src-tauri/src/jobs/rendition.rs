//! Render a finished song again with another number of steps and keep both results.
use super::{
    output,
    progress::{render_percent, Milestones},
};
use crate::{
    audio_facts,
    engine::progress::Progress,
    error::{Error, Result},
    flash::{self, RERENDERED},
    model_runs::Recording,
    renditions,
    runtime::Operation,
    state::AppState,
};
use serde_json::{json, Value};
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

/// The request of the song with other steps. Nobody waits for a preview of a finished song, so
/// it is rendered in one pass. The overlap of two pieces has no effect then, but is kept for a
/// later retake or extension, which goes on from this rendition in pieces.
fn request(song: &Value, steps: u32) -> Value {
    let mut params = song.clone();
    params["inference_steps"] = json!(steps);
    params["flash"]["streaming"] = json!(false);
    params
}

async fn render(
    state: &AppState,
    id: &str,
    operation: &Operation,
    report: &impl Fn(Progress, u8),
) -> Result<()> {
    let cancel = operation.cancellation();
    let (song, steps) = state.db.rendition(id)?;
    let original = flash::original(&state.db, &song)?;
    let mut params = request(&song.params, steps);
    params[RERENDERED] = json!(original.session);
    let mut settings = state.db.settings()?;
    let selection = crate::admission::profile_for_song(&settings, &params)?;
    selection.apply(&mut settings)?;
    crate::admission::validate_saved_profile(&selection, &params)?;
    let milestones = Milestones::whole(&params);
    let recording = Recording::start(
        &state.db,
        &selection,
        &params,
        audio_facts::requested_duration(&params),
    );
    let generated = state
        .generate(operation, &settings, &selection, &params, |progress| {
            let percent = render_percent(&progress, 1, 1, milestones);
            report(progress, percent)
        })
        .await;
    recording.finish(state, &generated);
    let (bytes, extension, mut meta) = generated?;
    renditions::ensure_same_music(&song, &original.music, &meta)?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rendition_is_requested_in_one_pass_and_keeps_the_other_settings() {
        let asked = |flash: Value| request(&json!({"seed": 7, "flash": flash}), 100);
        let whole = json!({"seed": 7, "inference_steps": 100, "flash": {"streaming": false}});
        assert_eq!(asked(Value::Null), whole);
        assert_eq!(request(&json!({"seed": 7}), 100), whole);
        assert_eq!(asked(json!({"streaming": true})), whole);
        assert_eq!(
            asked(json!({"sampler": "ab3", "redo": 32}))["flash"],
            json!({"sampler": "ab3", "redo": 32, "streaming": false})
        );
    }
}
