//! The test report testers can copy. The app never sends it.
use super::{answer::Answer, EngineRequest};
use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Every field of the report. Texts, paths and messages of the engine have no place here.
#[derive(Debug, Deserialize, Serialize)]
pub(super) struct Report {
    result: String,
    exit_code: Option<i32>,
    app_version: String,
    app_revision: String,
    engine_revision: String,
    system: String,
    graphics_card: String,
    graphics_driver: Option<String>,
    memory_bytes: u64,
    graphics_memory_bytes: Option<u64>,
    requested_seconds: u32,
    vocals: bool,
    elapsed_seconds: f64,
    /// Seconds per stage and memory use, known only after a finished run.
    measurements: Option<serde_json::Value>,
}

/// One finished, failed or cancelled run.
pub(super) struct Run<'a> {
    pub engine_revision: &'a str,
    pub request: &'a EngineRequest,
    pub elapsed_seconds: f64,
    pub exit_code: Option<i32>,
    pub outcome: std::result::Result<&'a Answer, &'a Error>,
}

impl Report {
    pub(super) fn new(run: &Run<'_>) -> Result<Self> {
        let hardware = crate::hardware::inspect();
        let driver = hardware.nvidia.as_ref();
        Ok(Self {
            result: run.outcome.map_or_else(result_code, |_| "ok".into()),
            exit_code: run.exit_code,
            app_version: crate::updates::installed_version(),
            app_revision: env!("MUSIC_GENERATOR_BUILD_REVISION").into(),
            engine_revision: run.engine_revision.into(),
            system: format!("{} {}", std::env::consts::OS, std::env::consts::ARCH),
            graphics_card: hardware.gpu.clone(),
            graphics_driver: driver.and_then(|gpu| gpu.driver_version.clone()),
            memory_bytes: hardware.ram_bytes,
            graphics_memory_bytes: hardware.vram_bytes,
            requested_seconds: run.request.duration_seconds,
            vocals: run.request.has_vocals(),
            elapsed_seconds: (run.elapsed_seconds * 10.0).round() / 10.0,
            measurements: run.outcome.ok().map(serde_json::to_value).transpose()?,
        })
    }

    pub(super) fn save(&self, data: &Path) -> Result<()> {
        std::fs::write(file(data), serde_json::to_vec_pretty(self)?)?;
        Ok(())
    }
}

/// The report of the latest run in the form testers copy it.
pub(super) fn latest(data: &Path) -> Option<String> {
    let report: Report = serde_json::from_slice(&std::fs::read(file(data)).ok()?).ok()?;
    serde_json::to_string_pretty(&report).ok()
}

fn file(data: &Path) -> PathBuf {
    data.join("logs/flash-vulkan-report.json")
}

/// Only the app's own codes. Other errors can name files of the user.
fn result_code(error: &Error) -> String {
    match error {
        Error::Message(code) if code.starts_with("flash_vulkan_") => code.clone(),
        Error::Cancelled => "cancelled".into(),
        Error::EngineTimeout { .. } => "timeout".into(),
        _ => "app_error".into(),
    }
}
