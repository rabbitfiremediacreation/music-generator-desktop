//! The publisher's runtime as a signed engine package of this app.
//! App Sandbox starts no downloaded programs, so a Mac release can only use this one.
use super::{
    environment,
    layout::Layout,
    release,
    runtime::{self, Component},
};
use crate::{
    download::DownloadProgress,
    engine::process,
    engine_packages,
    error::{message, Error, Result},
};
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use tokio_util::sync::CancellationToken;

const ID: &str = "flash-runtime";

/// Whether this build brings the runtime as a package instead of setting it up itself.
pub(super) fn offered() -> bool {
    engine_packages::contains(ID)
}

/// Folder of the installed package. Another build of it counts as an update, not as installed.
pub(super) fn folder(data: &Path) -> Option<PathBuf> {
    engine_packages::current(data, ID).map(|directory| directory.join("engine").join(ID))
}

pub(super) fn service(folder: &Path) -> PathBuf {
    folder.join("flash-service")
}

pub(super) fn python(folder: &Path) -> PathBuf {
    folder.join("flash-python")
}

pub(super) fn bytes(data: &Path) -> u64 {
    runtime::folder_bytes(&engine_packages::package_root(data, ID))
}

/// An unfinished download is not another version.
pub(super) fn has_other_version(data: &Path) -> bool {
    folder(data).is_none() && engine_packages::is_active(data, ID)
}

pub(super) fn component() -> Component {
    Component {
        name: "package",
        version: release::VERSION,
        source: "https://github.com/ACE-Music/ACE-Music-V1-Flash/tree/v0.3.2",
        license: "Apache-2.0",
        bytes: engine_packages::download_bytes(ID),
    }
}

pub(super) async fn install(
    data: &Path,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress) + Send + Sync,
) -> Result<()> {
    engine_packages::install(data, ID, cancel, progress).await
}

pub(super) fn remove(data: &Path) -> Result<()> {
    engine_packages::uninstall(data, ID)
}

/// Let the packaged Python load the engine and start a worker, exactly as the service does.
pub(crate) async fn verify(
    folder: &Path,
    layout: &Layout,
    cancel: &CancellationToken,
) -> Result<()> {
    std::fs::create_dir_all(layout.work())?;
    let host = process::supervisor()?;
    let mut command = Command::new(&host);
    command
        .arg(folder.join("self_test.py"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    environment::for_service(&mut command, layout);
    environment::for_package(&mut command, &host, &python(folder));
    match runtime::run(command, cancel).await {
        Err(Error::Cancelled) => Err(Error::Cancelled),
        result => result
            .map(|_| ())
            .map_err(|_| message("flash_runtime_damaged")),
    }
}
