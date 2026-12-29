use super::{report, summary};
use crate::{catalog::Selection, error::Result, hardware, state::AppState};
use std::sync::Arc;
use tauri::State;

pub use summary::RunSummary;

/// Summarize the local records for the model manager. Agents never receive them through MCP.
#[tauri::command]
pub fn model_runs(state: State<'_, Arc<AppState>>) -> Result<Vec<RunSummary>> {
    Ok(summary::summarize(
        &state.db.model_runs(hardware::inspect())?,
    ))
}

/// Return the report text for the user to read. This command transmits nothing.
#[tauri::command]
pub fn model_run_report(state: State<'_, Arc<AppState>>, selection: Selection) -> Result<String> {
    let hardware = hardware::inspect();
    Ok(report::text(
        &selection,
        hardware,
        &state.db.model_runs(hardware)?,
    ))
}
