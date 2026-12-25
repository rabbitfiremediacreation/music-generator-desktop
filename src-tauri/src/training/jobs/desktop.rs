//! Commands of the desktop interface. Phones and agents have no access to trainings.
use super::Job;
use crate::{
    download::ProgressEvents,
    error::Result,
    state::AppState,
    training::{
        checks::{self, Check},
        options::{Length, Options},
        trainer::{self, TRAINERS},
    },
};
use serde::Serialize;
use std::sync::Arc;
use tauri::{AppHandle, Emitter, State};

type Desktop<'a> = State<'a, Arc<AppState>>;

/// A trainer that is installed, with the lengths it offers for a dataset.
#[derive(Serialize)]
pub struct Offer {
    id: &'static str,
    name: &'static str,
    license: &'static str,
    minimum_memory: Option<u64>,
    lengths: Vec<Choice>,
}

#[derive(Serialize)]
pub struct Choice {
    length: Length,
    options: Options,
}

#[tauri::command]
pub fn training_trainers(state: Desktop<'_>, dataset: String) -> Result<Vec<Offer>> {
    let dataset = state.db.training_dataset(&dataset)?;
    let clips = checks::training_clips(&dataset).count() as u32;
    let installed = TRAINERS.iter().filter(|trainer| {
        state
            .training_computer
            .installation(&state, trainer)
            .is_some()
    });
    let offers = installed.map(|trainer| Offer {
        id: trainer.id,
        name: trainer.name,
        license: trainer.license,
        minimum_memory: trainer.minimum_memory,
        lengths: Length::ALL
            .map(|length| Choice {
                length,
                options: length.options(trainer, clips),
            })
            .into(),
    });
    Ok(offers.collect())
}

#[tauri::command]
pub fn training_check(
    state: Desktop<'_>,
    dataset: String,
    trainer: String,
    options: Options,
) -> Result<Check> {
    let dataset = state.db.training_dataset(&dataset)?;
    checks::new_training(&state, trainer::find(&trainer)?, &options, &dataset)
}

/// Download the weights a trainer still needs.
#[tauri::command]
pub async fn training_download_weights(
    state: Desktop<'_>,
    app: AppHandle,
    trainer: String,
) -> Result<()> {
    let trainer = trainer::find(&trainer)?;
    let transfer = state.runtime.transfer("models", trainer.id)?;
    let progress = ProgressEvents::new(&app, "model-download-progress");
    let outcome = trainer::download(&state, trainer, &transfer.cancellation(), |update| {
        progress.report(update);
    })
    .await;
    drop(progress);
    drop(transfer);
    let _ = app.emit("models-changed", ());
    outcome
}

#[tauri::command]
pub fn training_jobs(state: Desktop<'_>, dataset: String) -> Result<Vec<Job>> {
    state.db.training_jobs(&dataset)
}

#[tauri::command]
pub fn training_start(
    state: Desktop<'_>,
    app: AppHandle,
    dataset: String,
    trainer: String,
    options: Options,
) -> Result<String> {
    let id = super::start(&state, &dataset, &trainer, &options)?;
    state.training_changed(&app);
    Ok(id)
}

#[tauri::command]
pub fn training_stop(state: Desktop<'_>, app: AppHandle, id: String) -> Result<bool> {
    let stopped = super::stop(&state, &id)?;
    state.training_changed(&app);
    Ok(stopped)
}

#[tauri::command]
pub fn training_resume(state: Desktop<'_>, app: AppHandle, id: String) -> Result<()> {
    super::resume(&state, &id)?;
    state.training_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn training_restart(state: Desktop<'_>, app: AppHandle, id: String) -> Result<()> {
    super::restart(&state, &id)?;
    state.training_changed(&app);
    Ok(())
}

#[tauri::command]
pub async fn training_delete_job(state: Desktop<'_>, app: AppHandle, id: String) -> Result<()> {
    super::delete(&state, &id).await?;
    state.training_changed(&app);
    Ok(())
}
