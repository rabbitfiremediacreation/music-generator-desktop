//! Make one piece of music for the listening comparison of a training.
use super::{
    output,
    progress::{render_percent, Milestones},
};
use crate::{
    engine::progress::Progress,
    error::{Error, Result},
    runtime::Operation,
    state::AppState,
    training::comparison,
};

/// Run one queued sample. It is kept beside the training and never becomes a song.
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
    match result {
        Ok(()) => report(Progress::new("complete"), 100),
        Err(error) => {
            let _ = state.db.fail_sample(id, &error.to_string());
        }
    }
    comparison::clean_up(state);
}

async fn render(
    state: &AppState,
    id: &str,
    operation: &Operation,
    report: &impl Fn(Progress, u8),
) -> Result<()> {
    let cancel = operation.cancellation();
    let (job, params) = state.db.running_sample(id)?;
    report(Progress::new("starting"), 0);
    let mut settings = state.db.settings()?;
    let selection = crate::admission::profile_for_song(&settings, &params)?;
    selection.apply(&mut settings)?;
    crate::admission::validate_saved_profile(&selection, &params)?;
    let milestones = (selection.provider == "ace-step").then_some(Milestones::TOKENS);
    let (bytes, extension, _) = state
        .generate(operation, &settings, &selection, &params, |progress| {
            let percent = render_percent(&progress, 1, 1, milestones);
            report(progress, percent)
        })
        .await?;
    report(Progress::new("saving"), 98);
    let folder = comparison::folder(state, &job);
    let file = output::save(&folder, id, &extension, bytes, &cancel, None).await?;
    let stored = state.db.finish_sample(id, &file);
    if !matches!(stored, Ok(true)) {
        let _ = tokio::fs::remove_file(folder.join(&file)).await;
    }
    if !stored? {
        return Err(Error::Cancelled);
    }
    Ok(())
}
