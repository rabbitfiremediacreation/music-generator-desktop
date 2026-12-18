//! Offline scene scoring, independent of the selected music generator.
mod frames;
pub(crate) mod install;
pub(crate) mod model;
mod score;
mod worker;

#[cfg(test)]
mod tests;

use crate::{
    error::{message, Result},
    runtime::{Operation, OperationKind},
    state::AppState,
    verification::ModelVerifier,
};
use serde::Deserialize;
use serde_json::Value;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};
use tauri::State;
use tokio_util::sync::CancellationToken;

pub const MAX_FRAMES: usize = 5;
pub const MAX_FRAME_CHARS: usize = 128 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    frames: Vec<String>,
    duration: Option<f64>,
}

/// The lease keeps generation, model removal and folder moves out of a running analysis.
pub struct Analysis {
    operation: Operation,
    executable: PathBuf,
    models_dir: PathBuf,
    request: Request,
}

impl Analysis {
    pub fn begin(state: &AppState, request: Request) -> Result<Self> {
        let operation = state.runtime.try_begin(OperationKind::Analysis)?;
        let settings = state.db.settings()?;
        if !settings.vision_enabled || !settings.setup_complete {
            return Err(message("vision_disabled"));
        }
        let status = model::manifest().status(
            &settings,
            &state.resources,
            &ModelVerifier::open(&state.db.root),
        );
        if !status.verified {
            return Err(message("vision_not_verified"));
        }
        if !status.runtime_available {
            return Err(message("vision_runtime_missing"));
        }
        request.validate()?;
        Ok(Self {
            operation,
            executable: model::executable(&state.resources),
            models_dir: settings.models_dir.into(),
            request,
        })
    }

    pub fn cancellation(&self) -> CancellationToken {
        self.operation.cancellation()
    }

    pub async fn run(self) -> Result<Value> {
        let cancel = self.cancellation();
        let process = worker::run(&self.executable, &self.models_dir, self.request);
        tokio::select! {
            biased;
            _ = cancel.cancelled() => Err(crate::error::Error::Cancelled),
            result = tokio::time::timeout(std::time::Duration::from_secs(180), process) =>
                result.map_err(|_| message("vision_timeout"))?,
        }
    }
}

/// Desktop cancellation must never interrupt a different request or an MCP operation.
#[derive(Default)]
pub struct DesktopRequest(Mutex<Option<(String, CancellationToken)>>);

#[tauri::command]
pub async fn suggest_music_from_images(
    state: State<'_, Arc<AppState>>,
    active: State<'_, DesktopRequest>,
    request: Request,
    request_id: String,
) -> Result<Value> {
    let analysis = Analysis::begin(&state, request)?;
    *active.0.lock().unwrap() = Some((request_id.clone(), analysis.cancellation()));
    let result = analysis.run().await;
    active
        .0
        .lock()
        .unwrap()
        .take_if(|(id, _)| id == &request_id);
    result
}

#[tauri::command]
pub fn cancel_image_analysis(active: State<'_, DesktopRequest>, request_id: String) {
    if let Some((id, cancel)) = active.0.lock().unwrap().as_ref() {
        if id == &request_id {
            cancel.cancel();
        }
    }
}
