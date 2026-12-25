//! Listening comparisons: the same music without an adapter and with some checkpoints of a
//! training. The results are kept with the training and never enter the library.
pub mod desktop;
mod model;
mod prompts;
mod store;

use super::{
    jobs::{self, Job, Status},
    take_over, trainer,
};
use crate::{
    db::Prepared,
    error::{message, Result},
    lora::{self, local, LoraUse},
    state::AppState,
    types::{id, GenerateRequest},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
pub(super) use store::samples;

const MOST_CANDIDATES: usize = 3;

/// Which description a sample was made from.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Prompt {
    HeldOut,
    Neutral,
}

/// One piece of music of a comparison.
#[derive(Clone, Debug, Serialize)]
pub struct Sample {
    pub id: String,
    pub prompt: Prompt,
    /// The checkpoint. The original model has none.
    pub step: Option<u32>,
    pub strength: Option<f64>,
    pub caption: String,
    pub status: String,
    pub error: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub steps: Vec<u32>,
    pub strength: f64,
    /// The description that does not come from the dataset.
    pub neutral: String,
}

/// A sample that is not stored yet.
struct Draft {
    id: String,
    prompt: Prompt,
    step: Option<u32>,
    adapter: Option<String>,
    params: Value,
}

/// A checkpoint in the models folder.
struct Candidate {
    step: u32,
    adapter: String,
}

/// Where the audio of a comparison lies.
pub(crate) fn folder(state: &AppState, job: &str) -> PathBuf {
    jobs::folder(&state.db.root, job).join("samples")
}

/// Queue a comparison. It replaces an earlier one of the same training.
pub async fn start(state: &AppState, job: &str, request: &Request) -> Result<()> {
    let job = comparable(state, job)?;
    let selection = model::find(state, trainer::find(&job.trainer)?)?;
    enqueue(state, &job, request, selection).await
}

/// The training, if it does not change at the moment.
fn comparable(state: &AppState, job: &str) -> Result<Job> {
    let job = state.db.training_job(job)?;
    match job.status {
        Status::Queued | Status::Running | Status::Stopping => Err(message("training_running")),
        Status::Stopped | Status::Done | Status::Failed => Ok(job),
    }
}

/// Keep the checkpoints in the models folder and queue the samples of a chosen model.
pub(super) async fn enqueue(
    state: &AppState,
    job: &Job,
    request: &Request,
    selection: crate::catalog::Selection,
) -> Result<()> {
    let steps = chosen_steps(request)?;
    let transfer = local::reserve(state)?;
    let models = PathBuf::from(state.db.settings()?.models_dir);
    let prepared = async {
        let mut candidates = Vec::new();
        for step in steps {
            let (folder, label) = take_over::candidate(&state.db, job, step)?;
            let cancel = transfer.cancellation();
            let adapter = local::import(&state.db.root, &models, folder, label, &cancel).await?;
            candidates.push(Candidate {
                step,
                adapter: adapter.id().into(),
            });
        }
        let dataset = state.db.training_dataset(&job.dataset_id)?;
        let provider = &selection.provider;
        let prompts = [
            prompts::held_out(&dataset, provider).map(|found| (Prompt::HeldOut, found.request)),
            Some((Prompt::Neutral, prompts::neutral(&request.neutral))),
        ];
        let prompts = prompts.into_iter().flatten().map(|(prompt, request)| {
            let model_selection = Some(selection.clone());
            (
                prompt,
                GenerateRequest {
                    model_selection,
                    ..request
                },
            )
        });
        let prompts: Vec<_> = prompts.collect();
        for (_, request) in &prompts {
            crate::text_budget::ensure_tokens(&state.db, &state.tokenizers, request)?;
        }
        state.runtime.enqueue(|| {
            let drafts = drafts(state, &prompts, &candidates, request.strength)?;
            state.db.replace_samples(&job.id, &drafts)
        })
    }
    .await;
    if let Ok(replaced) = &prepared {
        abort(state, replaced);
        remove_audio(state, &job.id, replaced);
    }
    state.refresh_engine_models();
    sweep(state);
    prepared.map(|_| ())
}

fn chosen_steps(request: &Request) -> Result<Vec<u32>> {
    let mut steps = request.steps.clone();
    steps.sort_unstable();
    steps.dedup();
    if !(1..=MOST_CANDIDATES).contains(&steps.len()) {
        return Err(message("training_comparison_steps"));
    }
    Ok(steps)
}

/// All samples in the order they are made. Those of one description share every parameter but the
/// adapter, and all of them share one seed.
fn drafts(
    state: &AppState,
    prompts: &[(Prompt, GenerateRequest)],
    candidates: &[Candidate],
    strength: f64,
) -> Result<Vec<Draft>> {
    let mut drafts = Vec::new();
    let mut seed = None;
    for (prompt, request) in prompts {
        let selection = state.db.request_selection(request)?;
        let profile = crate::catalog::generation_profile(&selection)?;
        let mut prepared = state.db.prepare(request, Some(&profile))?;
        let seed = *seed.get_or_insert_with(|| prepared.random_seed());
        prepared.set_seed(seed)?;
        drafts.push(Draft {
            id: id(),
            prompt: *prompt,
            step: None,
            adapter: None,
            params: prepared.params.clone(),
        });
        for candidate in candidates {
            drafts.push(with_adapter(
                state, *prompt, &prepared, candidate, strength,
            )?);
        }
    }
    Ok(drafts)
}

fn with_adapter(
    state: &AppState,
    prompt: Prompt,
    prepared: &Prepared,
    candidate: &Candidate,
    strength: f64,
) -> Result<Draft> {
    let models = PathBuf::from(state.db.settings()?.models_dir);
    let mut params = prepared.params.clone();
    let requested = LoraUse::new(candidate.adapter.clone(), strength);
    lora::store(
        &state.db.root,
        &models,
        &prepared.selection,
        &mut params,
        &requested,
    )?;
    Ok(Draft {
        id: id(),
        prompt,
        step: Some(candidate.step),
        adapter: Some(candidate.adapter.clone()),
        params,
    })
}

/// Stop samples that are waiting or being made. Finished ones stay.
pub fn stop(state: &AppState, samples: &[String]) -> Result<()> {
    for id in samples {
        state
            .runtime
            .cancel_song(id, || state.db.cancel_sample(id))?;
    }
    clean_up(state);
    Ok(())
}

/// Delete the comparison of a training with its audio.
pub fn delete(state: &AppState, job: &str) -> Result<()> {
    let samples = state.db.delete_samples(job)?;
    abandon(state, &samples);
    remove_audio(state, job, &samples);
    Ok(())
}

/// Let go of samples whose training, dataset or comparison was deleted.
pub(super) fn abandon(state: &AppState, samples: &[String]) {
    abort(state, samples);
    clean_up(state);
}

/// Stop the worker, if it makes one of these samples. They are already gone from the database.
fn abort(state: &AppState, samples: &[String]) {
    for id in samples {
        let _ = state.runtime.cancel_song(id, || Ok(true));
    }
}

/// The audio of a sample is named after it.
fn remove_audio(state: &AppState, job: &str, samples: &[String]) {
    let entries = std::fs::read_dir(folder(state, job));
    for path in entries
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
    {
        let name = path.file_stem().and_then(|name| name.to_str());
        if name.is_some_and(|name| samples.iter().any(|id| id == name)) {
            crate::leftovers::best_effort(&path, std::fs::remove_file(&path));
        }
    }
}

/// Delete the checkpoints in the models folder that no waiting sample needs. While an adapter is
/// being added this is left to the next time, at the latest to the next start of the app.
pub(crate) fn clean_up(state: &AppState) {
    if let Ok(_transfer) = local::reserve(state) {
        sweep(state);
    }
}

fn sweep(state: &AppState) {
    let removed = state.db.settings().and_then(|settings| {
        let needed = state.db.needed_candidates()?;
        let models = PathBuf::from(settings.models_dir);
        Ok(local::remove_candidates(&models, &needed))
    });
    match removed {
        Ok(true) => state.refresh_engine_models(),
        Ok(false) => {}
        Err(error) => tracing::warn!(%error, "Could not clean up after a comparison"),
    }
}

/// Go on with an interrupted comparison after a start of the app, like with songs.
pub(super) fn recover(db: &crate::db::Database) -> Result<()> {
    db.requeue_samples()?;
    let models = PathBuf::from(db.settings()?.models_dir);
    local::recover(&models, &db.needed_candidates()?);
    Ok(())
}
