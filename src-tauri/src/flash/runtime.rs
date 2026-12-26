//! Install, check and remove the isolated runtime. Nothing here touches another engine.
use super::{consent, environment, layout::Layout, package, release, PROVIDER};
use crate::{
    download::{self, DownloadProgress},
    error::{message, Error, Result},
    verification::{hash_file_with_progress, ModelVerifier},
};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::Stdio,
};
use tokio_util::sync::CancellationToken;

mod setup_log;

const RESERVE_BYTES: u64 = 1024 * 1024 * 1024;

/// Written last, so an interrupted installation never counts as installed.
#[derive(Debug, Serialize, Deserialize)]
struct Ready {
    version: String,
    service_sha256: String,
    uv_sha256: String,
    /// Interpreter of the managed environment, relative to the runtime folder.
    python: PathBuf,
}

#[derive(Debug, Deserialize)]
struct Prepared {
    python: PathBuf,
}

#[derive(Serialize)]
pub(crate) struct Component {
    pub name: &'static str,
    pub version: &'static str,
    pub source: &'static str,
    pub license: &'static str,
    /// Unknown sizes stay empty.
    pub bytes: Option<u64>,
}

/// Components outside the model files, with the sizes their publishers state.
pub(crate) fn components() -> Vec<Component> {
    if package::offered() {
        return vec![package::component()];
    }
    let Ok(release) = release::current() else {
        return Vec::new();
    };
    vec![
        Component {
            name: "acemusic",
            version: release::VERSION,
            source: "https://github.com/ACE-Music/ACE-Music-V1-Flash/releases/tag/v0.3.2",
            license: "Apache-2.0",
            bytes: Some(release.service.bytes),
        },
        Component {
            name: "uv",
            version: "0.13.12",
            source: "https://github.com/astral-sh/uv/releases/tag/0.13.12",
            license: "MIT OR Apache-2.0",
            bytes: Some(release.uv.bytes),
        },
        Component {
            name: "python",
            version: "3.13",
            source: "https://github.com/ACE-Music/ACE-Music-V1-Flash/blob/v0.3.2/uv.lock",
            license: "PSF-2.0",
            bytes: release.environment_bytes,
        },
    ]
}

fn ready(layout: &Layout) -> Option<Ready> {
    let ready: Ready = serde_json::from_slice(&fs::read(layout.ready_file()).ok()?).ok()?;
    (ready.version == release::VERSION
        && layout.service().is_file()
        && layout.runtime().join(&ready.python).is_file())
    .then_some(ready)
}

pub(crate) fn installed(data: &Path) -> bool {
    if package::offered() {
        return package::folder(data).is_some();
    }
    ready(&Layout::new(data)).is_some()
}

/// Another version's folder means that this app version brought a newer runtime.
pub(crate) fn has_other_version(data: &Path) -> bool {
    if package::offered() {
        return package::has_other_version(data);
    }
    !other_versions(&Layout::new(data)).is_empty()
}

fn other_versions(layout: &Layout) -> Vec<PathBuf> {
    let mut versions = layout.versions();
    versions.retain(|path| !path.ends_with(release::VERSION));
    versions
}

/// Remove what an unfinished installation of this version left in a location no longer used.
fn discard_leftovers(layout: &Layout) {
    let mut leftovers = layout.versions();
    leftovers.retain(|path| path.ends_with(release::VERSION) && *path != layout.runtime());
    clean_up(leftovers);
}

/// Remove folders nothing needs any more. A locked file must not stop the installation.
fn clean_up(folders: impl IntoIterator<Item = PathBuf>) {
    for folder in folders {
        if let Err(error) = remove_folder(&folder) {
            tracing::warn!(%error, "Flash installation cleanup failed");
        }
    }
}

/// Whether the app offers the publisher's service on this system at all, whatever the build.
pub(crate) fn ensure_offered() -> Result<()> {
    release::current().map(drop)
}

/// App Sandbox blocks programs that were downloaded at run time, so a Mac release build needs the
/// signed engine package. Report its absence before anything is downloaded.
pub(crate) fn ensure_supported() -> Result<()> {
    ensure_offered()?;
    let sandboxed =
        cfg!(target_os = "macos") && std::env::var_os("APP_SANDBOX_CONTAINER_ID").is_some();
    if sandboxed && !package::offered() {
        return Err(message("flash_macos_release_pending"));
    }
    Ok(())
}

/// Install the engine package, or download the pinned programs and let the official setup build
/// its locked environment.
pub(crate) async fn install(
    data: &Path,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress) + Send + Sync,
) -> Result<()> {
    consent::ensure(PROVIDER, data)?;
    ensure_supported()?;
    if package::offered() {
        return package::install(data, cancel, progress).await;
    }
    let layout = Layout::new(data);
    if ready(&layout).is_some() {
        return Ok(());
    }
    let release = release::current()?;
    let layout = layout.for_installation();
    discard_leftovers(&layout);
    layout.create_runtime()?;
    // Installed packages take about three times their compressed size.
    let environment = release.environment_bytes.unwrap_or_default();
    download::ensure_space(&layout.runtime(), environment * 3 + RESERVE_BYTES)?;
    let programs = [release.service.download(), release.uv.download()];
    let downloads = layout.downloads();
    let verifier = ModelVerifier::open(&downloads);
    download::announce(&downloads, &programs, &verifier, &progress);
    let service_sha256 = install_program(
        &layout,
        &release.service,
        &layout.service(),
        cancel,
        &progress,
    )
    .await?;
    let uv_sha256 = install_program(&layout, &release.uv, &layout.uv(), cancel, &progress).await?;
    progress(DownloadProgress {
        file: "python".into(),
        phase: "installing",
        downloaded: 0,
        total: 0,
        bytes_per_second: 0,
    });
    let python = prepare_environment(&layout, cancel).await?;
    activate(
        &layout,
        &Ready {
            version: release::VERSION.into(),
            service_sha256,
            uv_sha256,
            python,
        },
    )
}

/// Remove damaged programs for a fresh installation, but only where that one is possible.
/// The weights and all songs stay where they are.
pub(crate) fn discard(data: &Path) -> Result<()> {
    consent::ensure(PROVIDER, data)?;
    ensure_supported()?;
    if package::offered() {
        package::remove(data)?;
    }
    remove_folder(&Layout::new(data).runtime())
}

async fn install_program(
    layout: &Layout,
    archive: &release::Archive,
    target: &Path,
    cancel: &CancellationToken,
    progress: &impl Fn(DownloadProgress),
) -> Result<String> {
    let downloads = layout.downloads();
    fs::create_dir_all(&downloads)?;
    let file = download::download_pinned_model(
        &download::client()?,
        archive.url,
        &downloads,
        &archive.download(),
        &mut ModelVerifier::open(&downloads),
        cancel,
        progress,
    )
    .await?;
    let (program, destination) = (archive.program, target.to_owned());
    tokio::task::spawn_blocking(move || extract(&file, program, &destination))
        .await
        .map_err(|error| message(error.to_string()))??;
    hash_file_with_progress(target, cancel, |_, _| {}).await
}

/// Copy only the named program out of the archive; paths inside it are never used on disk.
fn extract(archive: &Path, program: &str, target: &Path) -> Result<()> {
    let temporary = target.with_extension("part");
    let is_program = |path: &Path| path.file_name().is_some_and(|name| name == program);
    let file = fs::File::open(archive)?;
    let found = if archive
        .extension()
        .is_some_and(|extension| extension == "zip")
    {
        let mut zip = zip::ZipArchive::new(file).map_err(|error| message(error.to_string()))?;
        let name = zip
            .file_names()
            .flatten()
            .find(|name| is_program(Path::new(name.as_ref())))
            .map(|name| name.into_owned());
        match name {
            Some(name) => {
                let mut entry = zip
                    .by_name(&name)
                    .map_err(|error| message(error.to_string()))?;
                write_program(&mut entry, &temporary)?;
                true
            }
            None => false,
        }
    } else {
        let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(file));
        let mut found = false;
        for entry in tar.entries()? {
            let mut entry = entry?;
            if entry.header().entry_type().is_file() && is_program(&entry.path()?) {
                write_program(&mut entry, &temporary)?;
                found = true;
                break;
            }
        }
        found
    };
    if !found {
        return Err(message("flash_package_invalid"));
    }
    fs::rename(temporary, target)?;
    Ok(())
}

fn write_program(source: &mut impl Read, target: &Path) -> Result<()> {
    let mut file = fs::File::create(target)?;
    std::io::copy(source, &mut file)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(0o755))?;
    }
    file.sync_all()?;
    Ok(())
}

/// Run the official setup. It writes only below the runtime folder and downloads no weights.
async fn prepare_environment(layout: &Layout, cancel: &CancellationToken) -> Result<PathBuf> {
    for folder in [
        layout.environment(),
        layout.config(),
        layout.cache(),
        layout.work(),
    ] {
        fs::create_dir_all(folder)?;
    }
    let log = layout.log(setup_log::NAME);
    fs::create_dir_all(log.parent().unwrap_or(&layout.root()))?;
    let mut command = std::process::Command::new(layout.service());
    command
        .args(["setup", "--json"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(fs::File::create(&log)?);
    environment::for_setup(&mut command, layout);
    let output = run(command, cancel)
        .await
        .map_err(|error| setup_log::explain(error, &log))?;
    let prepared: Prepared = output
        .lines()
        .rev()
        .find_map(|line| serde_json::from_str(line).ok())
        .ok_or_else(|| message("flash_setup_failed"))?;
    let python = prepared
        .python
        .strip_prefix(layout.runtime())
        .map_err(|_| message("flash_setup_failed"))?;
    Ok(python.to_owned())
}

/// Wait for a short-lived helper; cancelling ends it together with the programs it started.
pub(super) async fn run(
    mut command: std::process::Command,
    cancel: &CancellationToken,
) -> Result<String> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    let child = tokio::process::Command::from(command).spawn()?;
    let tree = ProcessTree(child.id());
    let output = tokio::select! {
        _ = cancel.cancelled() => return Err(Error::Cancelled),
        output = child.wait_with_output() => output?,
    };
    tree.finished();
    if !output.status.success() {
        return Err(message("flash_setup_failed"));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

struct ProcessTree(Option<u32>);

impl ProcessTree {
    fn finished(mut self) {
        self.0 = None;
    }
}

impl Drop for ProcessTree {
    fn drop(&mut self) {
        let Some(id) = self.0 else { return };
        #[cfg(unix)]
        // SAFETY: The id names the process group created for this child, which was not reaped yet.
        unsafe {
            libc::kill(-(id as i32), libc::SIGKILL);
        }
        #[cfg(windows)]
        let _ = std::process::Command::new("taskkill")
            .args(["/T", "/F", "/PID", &id.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

/// Publish the new runtime, then clean up what only the installation needed.
fn activate(layout: &Layout, ready: &Ready) -> Result<()> {
    let temporary = layout.ready_file().with_extension("tmp");
    fs::write(&temporary, serde_json::to_vec_pretty(ready)?)?;
    fs::rename(temporary, layout.ready_file())?;
    let leftovers = [layout.downloads(), layout.runtime().join("uv-cache")];
    clean_up(leftovers.into_iter().chain(other_versions(layout)));
    Ok(())
}

/// Check both programs against the recorded hashes and import the engine's Python package.
/// Where the service is withheld, nothing of an earlier installation is started.
pub(crate) async fn verify(data: &Path, cancel: &CancellationToken) -> Result<()> {
    ensure_offered()?;
    let layout = Layout::new(data);
    if package::offered() {
        let folder = package::folder(data).ok_or_else(|| message("engine_install_required"))?;
        return package::verify(&folder, &layout, cancel).await;
    }
    let ready = ready(&layout).ok_or_else(|| message("engine_install_required"))?;
    for (path, expected) in [
        (layout.service(), &ready.service_sha256),
        (layout.uv(), &ready.uv_sha256),
    ] {
        if hash_file_with_progress(&path, cancel, |_, _| {}).await? != *expected {
            return Err(message("flash_runtime_damaged"));
        }
    }
    let mut command = std::process::Command::new(layout.runtime().join(&ready.python));
    command
        .args(["-I", "-c", "import acemusic.engine"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    fs::create_dir_all(layout.work())?;
    environment::for_service(&mut command, &layout);
    match run(command, cancel).await {
        Err(Error::Cancelled) => Err(Error::Cancelled),
        result => result
            .map(|_| ())
            .map_err(|_| message("flash_runtime_damaged")),
    }
}

/// Remove programs, environment and caches. Consent, weights, sessions and songs stay.
pub(crate) fn remove(data: &Path) -> Result<()> {
    if package::offered() {
        package::remove(data)?;
    }
    let layout = Layout::new(data);
    remove_runtimes(&layout)?;
    for folder in [layout.cache(), layout.config(), layout.work()] {
        remove_folder(&folder)?;
    }
    Ok(())
}

/// Remove the versions in the short folder before the folder itself. If that fails, it keeps the
/// proof that it belongs to the app, and removing it can be tried again. The folder in the data
/// directory is removed as a whole, so a link in its place never leads to other files.
fn remove_runtimes(layout: &Layout) -> Result<()> {
    let mut versions = layout.versions();
    versions.retain(|path| !path.starts_with(layout.root()));
    for folder in versions.into_iter().chain(layout.locations()) {
        remove_folder(&folder)?;
    }
    Ok(())
}

/// Remove the audio and intermediate results behind retakes. Library songs are separate files.
pub(crate) fn clear_sessions(data: &Path) -> Result<()> {
    let layout = Layout::new(data);
    remove_folder(&layout.sessions())?;
    remove_folder(&layout.native_sessions())?;
    remove_folder(&layout.jobs())
}

fn remove_folder(path: &Path) -> Result<()> {
    match fs::remove_dir_all(path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

/// Space the installed runtime takes, as a package or from its own setup.
pub(crate) fn bytes(data: &Path) -> u64 {
    runtime_bytes(&Layout::new(data)) + package::bytes(data)
}

fn runtime_bytes(layout: &Layout) -> u64 {
    layout
        .locations()
        .iter()
        .map(|path| folder_bytes(path))
        .sum()
}

/// Size of a managed folder; links are counted, never followed.
pub(crate) fn folder_bytes(path: &Path) -> u64 {
    let entries = fs::read_dir(path).into_iter().flatten().flatten();
    entries
        .map(|entry| match entry.metadata() {
            Ok(metadata) if metadata.is_dir() => folder_bytes(&entry.path()),
            Ok(metadata) => metadata.len(),
            Err(_) => 0,
        })
        .sum()
}

#[cfg(test)]
mod tests;
