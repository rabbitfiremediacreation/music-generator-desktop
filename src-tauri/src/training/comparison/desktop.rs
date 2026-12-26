//! Commands of the desktop interface. Phones and agents have no access to comparisons.
use super::{model, prompts, Request};
use crate::{
    error::{message, Result},
    state::AppState,
    training::trainer,
};
use serde::Serialize;
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};

type Desktop<'a> = State<'a, Arc<AppState>>;

/// What a comparison of a training would use.
#[derive(Serialize)]
pub struct Offer {
    /// A reason why none can be made now, as a text of the interface.
    problem: Option<String>,
    held_out: Option<HeldOut>,
}

#[derive(Serialize)]
struct HeldOut {
    recording: String,
    caption: String,
}

#[tauri::command]
pub async fn training_comparison_offer(state: Desktop<'_>, job: String) -> Result<Offer> {
    let job = state.db.training_job(&job)?;
    let trainer = trainer::find(&job.trainer)?;
    let dataset = state.db.training_dataset(&job.dataset_id)?;
    let held_out = prompts::held_out(&dataset, trainer.provider);
    Ok(Offer {
        problem: model::find(&state, trainer)
            .err()
            .map(|error| error.to_string()),
        held_out: held_out.map(|found| HeldOut {
            recording: found.recording,
            caption: found.request.prompt,
        }),
    })
}

#[tauri::command]
pub async fn training_compare(
    state: Desktop<'_>,
    app: AppHandle,
    job: String,
    request: Request,
) -> Result<()> {
    super::start(&state, &job, &request).await?;
    state.training_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn training_stop_samples(
    state: Desktop<'_>,
    app: AppHandle,
    samples: Vec<String>,
) -> Result<()> {
    super::stop(&state, &samples)?;
    state.training_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn training_delete_comparison(state: Desktop<'_>, app: AppHandle, job: String) -> Result<()> {
    super::delete(&state, &job)?;
    state.training_changed(&app);
    Ok(())
}

/// The path of the audio of a finished sample, which the interface may then play.
#[tauri::command]
pub fn training_sample_audio(state: Desktop<'_>, app: AppHandle, id: String) -> Result<String> {
    let (job, file) = state.db.sample_file(&id)?;
    let path = super::folder(&state, &job).join(file);
    let missing = || message("training_audio_missing");
    if !path.is_file() {
        return Err(missing());
    }
    app.asset_protocol_scope()
        .allow_file(&path)
        .map_err(|_| missing())?;
    Ok(path.to_string_lossy().into())
}
