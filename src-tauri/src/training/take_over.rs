//! From a checkpoint of a training to an adapter that is offered for songs.
use super::{
    jobs::{self, Job},
    trainer,
};
use crate::{
    db::Database,
    error::{message, Result},
    lora::{
        local::{self, Label, Trained},
        Adapter,
    },
    state::AppState,
};
use std::{path::PathBuf, sync::Arc};
use tauri::{AppHandle, Emitter, State};

/// Copy a checkpoint into the models folder. From then on it does not depend on the training.
pub(crate) async fn take_over(
    state: &AppState,
    job: &str,
    step: u32,
    name: &str,
) -> Result<Adapter> {
    if name.trim().is_empty() {
        return Err(message("training_name"));
    }
    let job = state.db.training_job(job)?;
    let folder = jobs::adapter(&state.db, &job.id, Some(step))?;
    let label = Label {
        name: Some(name.into()),
        ..label(&state.db, &job, step)?
    };
    local::keep(state, folder, label).await
}

/// The folder of a checkpoint, and how it is kept while a comparison needs it.
pub(super) fn candidate(db: &Database, job: &Job, step: u32) -> Result<(PathBuf, Label)> {
    let folder = jobs::adapter(db, &job.id, Some(step))?;
    let mut label = label(db, job, step)?;
    if let Some(trained) = &mut label.trained {
        trained.candidate = true;
    }
    Ok((folder, label))
}

fn label(db: &Database, job: &Job, step: u32) -> Result<Label> {
    let trainer = trainer::find(&job.trainer)?;
    Ok(Label {
        name: None,
        family: Some(trainer.family),
        trained: Some(Trained {
            trainer: trainer.id.into(),
            step,
            rank: job.options.rank,
            alpha: job.options.alpha,
            trigger: jobs::trigger(db, &job.id),
            candidate: false,
        }),
    })
}

#[tauri::command]
pub(crate) async fn training_take_over(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    job: String,
    step: u32,
    name: String,
) -> Result<Adapter> {
    let adapter = take_over(&state, &job, step, &name).await?;
    let _ = app.emit("models-changed", ());
    Ok(adapter)
}
