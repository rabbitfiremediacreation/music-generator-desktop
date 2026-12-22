//! The test report testers can copy. The app never sends it. Texts of the user and paths have no place in it.
use super::LabsEngine;
use crate::error::{Error, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The latest start of an engine: what every engine reports, followed by its own facts.
#[derive(Debug, Deserialize, Serialize)]
pub(super) struct Report<T> {
    #[serde(flatten)]
    common: Common,
    #[serde(flatten)]
    details: T,
}

#[derive(Debug, Deserialize, Serialize)]
struct Common {
    operation: String,
    result: String,
    exit_code: Option<i32>,
    app_version: String,
    app_revision: String,
    engine_revision: String,
    system: String,
    memory_bytes: u64,
    /// The card the app picked for the engine. Missing if none was found or the user picked one.
    selected_graphics_card: Option<String>,
    /// What the system reports. With several cards, driver and memory may belong to another one.
    system_graphics_cards: String,
    system_graphics_driver: Option<String>,
    system_graphics_memory_bytes: Option<u64>,
    requested_seconds: Option<u32>,
    vocals: Option<bool>,
    elapsed_seconds: f64,
}

/// One finished, failed or cancelled start of an engine.
pub(super) struct Run<'a> {
    pub engine: LabsEngine,
    pub engine_revision: &'a str,
    /// Missing when the engine only checked the graphics card.
    pub song: Option<Song>,
    pub elapsed_seconds: f64,
    /// Missing when the process did not end by itself.
    pub exit_code: Option<i32>,
    pub failure: Option<&'a Error>,
}

/// What the report tells about the requested song.
pub(super) struct Song {
    pub seconds: u32,
    pub vocals: bool,
}

impl Run<'_> {
    /// Replace the report of the previous run. A report that cannot be kept does not fail the run.
    pub fn keep_report(&self, details: impl Serialize, data: &Path) {
        let report = Report {
            common: self.common(),
            details,
        };
        if let Err(error) = save(&report, &file(self.engine, data)) {
            tracing::warn!(%error, "Could not keep the Labs test report");
        }
    }

    fn common(&self) -> Common {
        let hardware = crate::hardware::inspect();
        let driver = hardware.nvidia.as_ref();
        let song = self.song.as_ref();
        Common {
            operation: song.map_or("check", |_| "generate_audio").into(),
            result: self
                .failure
                .map_or_else(|| "ok".into(), |error| result_code(self.engine, error)),
            exit_code: self.exit_code,
            app_version: crate::updates::installed_version(),
            app_revision: env!("MUSIC_GENERATOR_BUILD_REVISION").into(),
            engine_revision: self.engine_revision.into(),
            system: system(),
            memory_bytes: hardware.ram_bytes,
            selected_graphics_card: crate::hardware::vulkan_card().map(Into::into),
            system_graphics_cards: crate::hardware::graphics_cards(),
            system_graphics_driver: driver.and_then(|gpu| gpu.driver_version.clone()),
            system_graphics_memory_bytes: hardware.vram_bytes,
            requested_seconds: song.map(|song| song.seconds),
            vocals: song.map(|song| song.vocals),
            elapsed_seconds: (self.elapsed_seconds * 10.0).round() / 10.0,
        }
    }
}

/// The report of the latest run in the form testers copy it. `T` drops everything it does not know.
/// Builds without the engine do not even open a report that a Develop build left behind.
pub(super) fn latest<T: DeserializeOwned + Serialize>(
    engine: LabsEngine,
    data: &Path,
) -> Option<String> {
    latest_if::<T>(engine.offered(), engine, data)
}

fn latest_if<T: DeserializeOwned + Serialize>(
    offered: bool,
    engine: LabsEngine,
    data: &Path,
) -> Option<String> {
    if !offered {
        return None;
    }
    let content = std::fs::read(file(engine, data)).ok()?;
    let report: Report<T> = serde_json::from_slice(&content).ok()?;
    serde_json::to_string_pretty(&report).ok()
}

fn save(report: &impl Serialize, file: &Path) -> Result<()> {
    std::fs::write(file, serde_json::to_vec_pretty(report)?)?;
    Ok(())
}

fn file(engine: LabsEngine, data: &Path) -> PathBuf {
    data.join(format!("logs/{}-report.json", engine.file_name()))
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

/// Only the app's own codes. Other errors can name files of the user.
fn result_code(engine: LabsEngine, error: &Error) -> String {
    match error {
        Error::Message(code) if engine.owns(code) => code.clone(),
        Error::Cancelled => "cancelled".into(),
        _ => "app_error".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn other_builds_do_not_read_a_report_left_by_a_develop_build() {
        let data = tempfile::tempdir().unwrap();
        std::fs::create_dir(data.path().join("logs")).unwrap();
        for engine in LabsEngine::ALL {
            let run = Run {
                engine,
                engine_revision: "c0ffee",
                song: None,
                elapsed_seconds: 1.0,
                exit_code: Some(0),
                failure: None,
            };
            run.keep_report(json!({}), data.path());
            let read = |offered| latest_if::<Value>(offered, engine, data.path());
            assert!(read(true).unwrap().contains("c0ffee"), "{engine:?}");
            assert_eq!(read(false), None, "{engine:?}");
        }
    }
}
