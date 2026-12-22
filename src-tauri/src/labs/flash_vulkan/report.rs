//! The test report testers can copy. The app never sends it.
use super::{
    answer::{self, Answer},
    call::Ended,
    EngineRequest,
};
use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Every field of the report. Texts of the user and paths have no place here.
#[derive(Debug, Deserialize, Serialize)]
pub(super) struct Report {
    operation: String,
    result: String,
    exit_code: Option<i32>,
    /// Why the engine rejected the graphics card.
    engine_message: Option<String>,
    app_version: String,
    app_revision: String,
    engine_revision: String,
    system: String,
    memory_bytes: u64,
    /// The card that did the work, named by the engine.
    engine_graphics_card: Option<String>,
    /// The card the app picked for the engine. Missing if none was found or the user picked one.
    selected_graphics_card: Option<String>,
    /// What the system reports. With several cards, driver and memory may belong to another one.
    system_graphics_cards: String,
    system_graphics_driver: Option<String>,
    system_graphics_memory_bytes: Option<u64>,
    requested_seconds: Option<u32>,
    vocals: Option<bool>,
    elapsed_seconds: f64,
    /// Seconds per stage and memory use, known only after a finished run.
    measurements: Option<serde_json::Value>,
}

/// One finished, failed or cancelled start of the engine.
pub(super) struct Run<'a> {
    pub engine_revision: &'a str,
    /// Missing when the engine only checked the graphics card.
    pub request: Option<&'a EngineRequest>,
    pub elapsed_seconds: f64,
    /// Missing when the process did not end by itself.
    pub ended: Option<&'a Ended>,
    pub outcome: std::result::Result<Option<&'a Answer>, &'a Error>,
}

impl Run<'_> {
    /// The engine names its card only in a successful answer, which can still come with a damaged song.
    fn engine_graphics_card(&self) -> Option<String> {
        let Ended { exit_code, stdout } = self.ended?;
        let card = match self.request {
            Some(_) => answer::read(*exit_code, stdout).map(|answer| answer.graphics_card),
            None => answer::read_check(*exit_code, stdout),
        };
        card.ok().map(|name| answer::without_paths(&name))
    }

    /// Replace the report of the previous run. A report that cannot be kept does not fail the run.
    pub(super) fn keep_report(&self, data: &Path) {
        if let Err(error) = Report::new(self).and_then(|report| report.save(data)) {
            tracing::warn!(%error, "Could not keep the Labs test report");
        }
    }
}

impl Report {
    fn new(run: &Run<'_>) -> Result<Self> {
        let hardware = crate::hardware::inspect();
        let driver = hardware.nvidia.as_ref();
        Ok(Self {
            operation: run.request.map_or("check", |_| "generate_audio").into(),
            result: run.outcome.map_or_else(result_code, |_| "ok".into()),
            exit_code: run.ended.and_then(|ended| ended.exit_code),
            engine_message: run
                .ended
                .and_then(|ended| answer::device_message(&ended.stdout)),
            app_version: crate::updates::installed_version(),
            app_revision: env!("MUSIC_GENERATOR_BUILD_REVISION").into(),
            engine_revision: run.engine_revision.into(),
            system: system(),
            memory_bytes: hardware.ram_bytes,
            engine_graphics_card: run.engine_graphics_card(),
            selected_graphics_card: crate::hardware::vulkan_card().map(Into::into),
            system_graphics_cards: crate::hardware::graphics_cards(),
            system_graphics_driver: driver.and_then(|gpu| gpu.driver_version.clone()),
            system_graphics_memory_bytes: hardware.vram_bytes,
            requested_seconds: run.request.map(|request| request.duration_seconds),
            vocals: run.request.map(EngineRequest::has_vocals),
            elapsed_seconds: (run.elapsed_seconds * 10.0).round() / 10.0,
            measurements: run
                .outcome
                .ok()
                .flatten()
                .map(serde_json::to_value)
                .transpose()?,
        })
    }

    fn save(&self, data: &Path) -> Result<()> {
        std::fs::write(file(data), serde_json::to_vec_pretty(self)?)?;
        Ok(())
    }
}

/// Name, version and architecture, such as `windows 11 (26100) x86_64`.
fn system() -> String {
    let version = sysinfo::System::os_version().unwrap_or_default();
    format!(
        "{} {version} {}",
        std::env::consts::OS,
        std::env::consts::ARCH
    )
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
        _ => "app_error".into(),
    }
}
