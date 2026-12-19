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

/// What the service of `release::VERSION` answers to `--version`.
pub(crate) const SERVICE_ANSWER: &str = "acemusic 0.3.2 (ACE Music V1 Flash)";
/// What `self_test.py` prints once Python loaded the engine and started a worker.
pub(crate) const PYTHON_ANSWER: &str = "flash-python/1";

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

/// Start both programs of the package. Python also loads the engine and starts a worker,
/// exactly as the service does.
pub(crate) async fn verify(
    folder: &Path,
    layout: &Layout,
    cancel: &CancellationToken,
) -> Result<()> {
    std::fs::create_dir_all(layout.work())?;
    let host = process::supervisor()?;
    let mut version = process::probe_command(&service(folder))?.into_std();
    version.arg("--version");
    let mut self_test = Command::new(&host);
    self_test.arg(folder.join("self_test.py"));
    for (mut command, answer) in [(version, SERVICE_ANSWER), (self_test, PYTHON_ANSWER)] {
        environment::for_service(&mut command, layout);
        environment::for_package(&mut command, &host, &python(folder));
        expect(command, answer, cancel).await?;
    }
    Ok(())
}

/// A program that does not start, fails or answers something else is damaged.
async fn expect(mut command: Command, answer: &str, cancel: &CancellationToken) -> Result<()> {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    match runtime::run(command, cancel).await {
        Err(Error::Cancelled) => Err(Error::Cancelled),
        Ok(output) if output.trim() == answer => Ok(()),
        _ => Err(message("flash_runtime_damaged")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_expected_service_is_the_pinned_version() {
        let version = format!("acemusic {} ", release::VERSION);
        assert!(SERVICE_ANSWER.starts_with(&version));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn only_the_expected_answer_of_a_successful_program_passes() {
        let check = |script: &str| {
            let mut command = Command::new("/bin/sh");
            command.args(["-c", script]);
            async move { expect(command, PYTHON_ANSWER, &CancellationToken::new()).await }
        };
        assert!(check("echo flash-python/1").await.is_ok());
        for script in [
            "echo flash-python/2",
            "true",
            "echo flash-python/1; exit 1",
            "kill -9 $$",
        ] {
            let error = check(script).await.unwrap_err().to_string();
            assert_eq!(error, "flash_runtime_damaged", "{script}");
        }
        let cancel = CancellationToken::new();
        let missing = expect(Command::new("/missing"), PYTHON_ANSWER, &cancel).await;
        let error = missing.unwrap_err().to_string();
        assert_eq!(error, "flash_runtime_damaged");
    }
}
