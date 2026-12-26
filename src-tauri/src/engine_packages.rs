use crate::{
    download,
    error::{message, Error, Result},
    install_staging::{ENGINE_PACKAGES_DIR, ENGINE_PACKAGES_VERSION},
    runtime::OperationKind,
    state::AppState,
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tokio_util::sync::CancellationToken;

mod install;
mod probe;
mod status;
#[cfg(test)]
mod tests;

pub(crate) use install::install;
use install::{install_archive, installing, remove};
pub use probe::cli;
#[cfg(target_os = "macos")]
pub(crate) use probe::install_probe_archives;
use status::EnginePackageStatus;

pub(crate) const ACE_ENTRY: &str = if cfg!(windows) {
    "engine/ace-server.exe"
} else if cfg!(target_os = "macos") {
    "engine/libace-server-plugin.dylib"
} else {
    "engine/ace-server"
};

#[derive(Deserialize)]
struct Release {
    format: u32,
    tag: String,
    packages: Vec<Package>,
}

#[derive(Clone, Deserialize)]
struct Package {
    id: String,
    executable: String,
    #[serde(default)]
    additional_executables: Vec<String>,
    revision: String,
    file: String,
    sha256: String,
    bytes: u64,
    unpacked_bytes: u64,
}

#[derive(Deserialize, Serialize)]
struct Installed {
    directory: String,
    revision: String,
    sha256: String,
}

fn release() -> &'static Release {
    static RELEASE: OnceLock<Release> = OnceLock::new();
    RELEASE.get_or_init(|| {
        let release: Release = serde_json::from_str(include_str!(concat!(
            env!("OUT_DIR"),
            "/engine-packages.json"
        )))
        .expect("valid desktop engine package manifest");
        assert_eq!(release.format, 1);
        release
    })
}

pub(crate) fn managed() -> bool {
    !release().packages.is_empty()
}

const LEGACY_PYTORCH_PACKAGES: [&str; 2] = ["mimetic", "text2midi"];
const TEXT2MIDI_ENTRY: &str = "engine/text2midi/text2midi-runner";

pub(crate) fn package_root(data: &Path, id: &str) -> PathBuf {
    data.join(ENGINE_PACKAGES_DIR)
        .join(ENGINE_PACKAGES_VERSION)
        .join(id)
}

fn active_installation(data: &Path, id: &str) -> Option<(Installed, PathBuf)> {
    let root = package_root(data, id);
    let installed: Installed =
        serde_json::from_slice(&fs::read(root.join("current.json")).ok()?).ok()?;
    let directory = root.join(
        uuid::Uuid::parse_str(&installed.directory)
            .ok()?
            .to_string(),
    );
    Some((installed, directory))
}

impl Package {
    fn root(&self, data: &Path) -> PathBuf {
        package_root(data, &self.id)
    }

    fn removed_root(&self, data: &Path) -> PathBuf {
        self.root(data)
            .with_file_name(format!(".removed-{}", self.id))
    }

    fn installed(&self, data: &Path) -> Option<(Installed, PathBuf)> {
        let (installed, directory) = active_installation(data, &self.id)?;
        self.files_ready(&directory)
            .then_some((installed, directory))
    }

    /// Identify a complete installation by its revision, independent of how its ZIP was packed.
    fn is_current(&self, installed: &Installed, directory: &Path) -> bool {
        installed.revision == self.revision && self.files_ready(directory)
    }

    /// Whether a usable installation differs from the revision this app was built with.
    fn update_available(&self, data: &Path) -> bool {
        active_installation(data, &self.id)
            .filter(|(_, directory)| directory.join(&self.executable).is_file())
            .map_or_else(
                || self.has_legacy_pytorch(data),
                |(installed, directory)| !self.is_current(&installed, &directory),
            )
    }

    fn files_ready(&self, directory: &Path) -> bool {
        directory.join(&self.executable).is_file()
            && self
                .additional_executables
                .iter()
                .all(|entry| directory.join(entry).is_file())
    }

    fn has_executable(&self, executable: &Path) -> bool {
        Path::new(&self.executable) == executable
            || self
                .additional_executables
                .iter()
                .any(|entry| Path::new(entry) == executable)
    }

    /// Resolve the requested runner from the active package while its replacement is pending.
    fn installed_resources(&self, data: &Path, executable: &Path) -> Option<PathBuf> {
        let active = |id| {
            let (_, directory) = active_installation(data, id)?;
            directory.join(executable).is_file().then_some(directory)
        };
        active(&self.id).or_else(|| {
            if self.id != "pytorch" {
                return None;
            }
            match executable.to_str()? {
                entry if entry == self.executable => active("mimetic"),
                TEXT2MIDI_ENTRY => active("text2midi"),
                _ => None,
            }
        })
    }

    fn has_legacy_pytorch(&self, data: &Path) -> bool {
        self.id == "pytorch"
            && LEGACY_PYTORCH_PACKAGES
                .iter()
                .any(|id| package_root(data, id).join("current.json").is_file())
    }
}

fn find(id: &str) -> Option<&'static Package> {
    release().packages.iter().find(|package| package.id == id)
}

fn providing(executable: &Path) -> Option<&'static Package> {
    release()
        .packages
        .iter()
        .find(|package| package.has_executable(executable))
}

/// Id of the package that provides this executable.
pub(crate) fn package_for(executable: &Path) -> Option<&'static str> {
    providing(executable).map(|package| package.id.as_str())
}

pub(crate) fn contains(id: &str) -> bool {
    find(id).is_some()
}

/// Folder of the package if it is installed in exactly the revision this app was built with.
pub(crate) fn current(data: &Path, id: &str) -> Option<PathBuf> {
    let package = find(id)?;
    let (installed, directory) = package.installed(data)?;
    package
        .is_current(&installed, &directory)
        .then_some(directory)
}

/// Whether any revision of the package is installed.
pub(crate) fn is_active(data: &Path, id: &str) -> bool {
    active_installation(data, id).is_some()
}

pub(crate) fn download_bytes(id: &str) -> Option<u64> {
    find(id).map(|package| package.bytes)
}

pub(crate) fn uninstall(data: &Path, id: &str) -> Result<()> {
    find(id).map_or(Ok(()), |package| remove(package, data))
}

pub(crate) fn resources_for(bundled: &Path, data: &Path, executable: &Path) -> PathBuf {
    providing(executable)
        .and_then(|package| package.installed_resources(data, executable))
        .unwrap_or_else(|| bundled.to_owned())
}

/// Whether the installed package that provides this executable is outdated.
pub(crate) fn update_available(data: &Path, executable: &Path) -> bool {
    providing(executable).is_some_and(|package| package.update_available(data))
}

pub(crate) fn ace_resources(bundled: &Path, data: &Path) -> PathBuf {
    resources_for(bundled, data, Path::new(ACE_ENTRY))
}

pub(crate) fn ace_download_bytes(bundled: &Path, data: &Path) -> u64 {
    if crate::engine::engine_path(&ace_resources(bundled, data)).is_file() {
        return 0;
    }
    release()
        .packages
        .iter()
        .find(|package| package.id == "ace-step")
        .map_or(0, |package| package.bytes)
}

#[tauri::command]
pub(crate) fn engine_package_status(state: State<'_, Arc<AppState>>) -> Vec<EnginePackageStatus> {
    status::inventory(&state.resources, &state.db.root)
}

/// The installed engines with their versions, for problem reports.
pub(crate) fn installed_versions(resources: &Path, data: &Path) -> Result<serde_json::Value> {
    status::installed_versions(resources, data)
}

#[tauri::command]
pub(crate) async fn remove_engine_package(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    id: String,
) -> Result<()> {
    let package = release()
        .packages
        .iter()
        .find(|package| package.id == id)
        .ok_or_else(|| message("engine_package_unavailable"))?;
    let state = state.inner().clone();
    tokio::task::spawn_blocking(move || {
        let result = remove_stopped(&state, package);
        let _ = app.emit("models-changed", ());
        result
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

/// Stop the engine of this package before its files change. The caller holds the operation permit.
fn stop_package(state: &AppState, id: &str) {
    if id == "ace-step" {
        state.stop_engine();
    } else {
        state.flash.stop_from(&package_root(&state.db.root, id));
    }
}

fn remove_stopped(state: &AppState, package: &Package) -> Result<()> {
    let _operation = state.runtime.try_begin(OperationKind::Models)?;
    stop_package(state, &package.id);
    let result = remove(package, &state.db.root);
    if package.id == "ace-step" {
        state.synthesis_probe.clear();
    }
    result
}

#[tauri::command]
pub(crate) async fn install_engine_package(
    state: State<'_, Arc<AppState>>,
    app: AppHandle,
    id: Option<String>,
    title: Option<String>,
) -> Result<()> {
    let archive = if let Some(title) = title {
        let dialog_app = app.clone();
        let selected = tokio::task::spawn_blocking(move || {
            let mut dialog = dialog_app
                .dialog()
                .file()
                .set_title(title)
                .add_filter("ZIP", &["zip"]);
            if let Some(window) = dialog_app.get_webview_window("main") {
                dialog = dialog.set_parent(&window);
            }
            dialog
                .blocking_pick_file()
                .map(|file| {
                    file.into_path()
                        .map_err(|_| message("engine_package_invalid"))
                })
                .transpose()
        })
        .await
        .map_err(|_| message("dialog_failed"))??;
        let Some(archive) = selected else {
            return Ok(());
        };
        Some(archive)
    } else {
        None
    };
    let package = release()
        .packages
        .iter()
        .find(|package| match &archive {
            Some(archive) => archive
                .file_name()
                .is_some_and(|name| name == std::ffi::OsStr::new(&package.file)),
            None => id.as_deref() == Some(&package.id),
        })
        .ok_or_else(|| {
            message(if archive.is_some() {
                "engine_package_invalid"
            } else {
                "engine_package_unavailable"
            })
        })?;
    let state = state.inner().clone();
    tokio::spawn(async move {
        let progress = download::ProgressEvents::new(&app, "engine-download-progress");
        let result = if let Some(archive) = archive {
            import_archive(&state, package, archive, |update| progress.report(update)).await
        } else {
            let transfer = state.runtime.transfer("engines", &package.id)?;
            install_background(&state, &package.id, &transfer.cancellation(), |update| {
                progress.report(update)
            })
            .await
        };
        drop(progress);
        let _ = app.emit("models-changed", ());
        result
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

async fn import_archive(
    state: &AppState,
    package: &Package,
    archive: PathBuf,
    progress: impl Fn(download::DownloadProgress),
) -> Result<()> {
    let operation = state.runtime.try_begin(OperationKind::Models)?;
    let root = package.root(&state.db.root);
    fs::create_dir_all(&root)?;
    download::ensure_space(&root, package.unpacked_bytes)?;
    progress(installing(&package.file));
    stop_package(state, &package.id);
    install_archive(package, &state.db.root, archive, &operation.cancellation()).await?;
    if package.id == "ace-step" {
        state.synthesis_probe.clear();
    }
    Ok(())
}

pub(crate) async fn install_background(
    state: &AppState,
    id: &str,
    cancel: &CancellationToken,
    progress: impl Fn(download::DownloadProgress),
) -> Result<()> {
    let package = release()
        .packages
        .iter()
        .find(|package| package.id == id)
        .ok_or_else(|| message("engine_package_unavailable"))?;
    let file = install::fetch_archive(
        package,
        &state.db.root,
        &install::release_url(package),
        cancel,
        &progress,
    )
    .await?;
    let _operation = tokio::select! {
        biased;
        _ = cancel.cancelled() => return Err(Error::Cancelled),
        operation = state.runtime.begin(OperationKind::ModelActivation) => operation?,
    };
    if file.is_some() {
        stop_package(state, id);
    }
    install::publish_archive(package, &state.db.root, file, cancel, &progress).await?;
    if id == "ace-step" {
        state.synthesis_probe.clear();
    }
    Ok(())
}
