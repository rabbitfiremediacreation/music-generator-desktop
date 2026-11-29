use crate::{
    download::DownloadProgress,
    error::{message, Error, Result},
    state::AppState,
};
use serde_json::Value;
use std::{
    ffi::{OsStr, OsString},
    fs::File,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{ExitStatus, Stdio},
    time::{Duration, Instant},
};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_util::sync::CancellationToken;

#[cfg(all(
    test,
    any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "linux", target_arch = "x86_64")
    )
))]
mod tests;

const RUNNER: &[u8] = include_bytes!("../../../scripts/desktop/stems-runtime/runner.py");
const PACKAGES: &[&str] = &["demucs==4.0.1", "safetensors==0.6.2", "soundfile==0.13.1"];
// Cold imports of PyTorch and Demucs can take several minutes on Windows.
const PROBE_TIMEOUT: Duration = Duration::from_secs(300);

pub fn supported() -> bool {
    cfg!(any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(
            any(target_os = "linux", target_os = "windows"),
            target_arch = "x86_64"
        )
    ))
}

/// Device the Demucs runner prefers. Apple Silicon uses PyTorch's Metal backend
/// (MPS) and repeats a failed Metal run on the CPU; other platforms use the CPU.
pub fn accelerator() -> &'static str {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "mps"
    } else {
        "cpu"
    }
}

fn directory(root: &Path) -> PathBuf {
    root.join("stem-runtime").join("demucs-4.0.1")
}

fn python(env: &Path) -> PathBuf {
    env.join(if cfg!(windows) {
        "Scripts/python.exe"
    } else {
        "bin/python"
    })
}

const BUNDLED_ENTRY: &str = "engine/pytorch/stem-runner";

fn bundled_runner(state: &AppState) -> Option<PathBuf> {
    if !cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        return None;
    }
    let resources = crate::engine_packages::resources_for(
        &state.resources,
        &state.db.root,
        Path::new(BUNDLED_ENTRY),
    );
    let executable = resources.join(BUNDLED_ENTRY);
    (executable.is_file()
        && std::fs::read(executable.with_file_name("stem_runner.py"))
            .is_ok_and(|bytes| bytes == RUNNER))
    .then_some(executable)
}

pub fn external_python_required(state: &AppState) -> bool {
    !(cfg!(all(target_os = "macos", target_arch = "aarch64"))
        && (bundled_runner(state).is_some() || crate::engine_packages::contains("pytorch")))
}

pub fn installed(state: &AppState) -> bool {
    if !external_python_required(state) {
        return bundled_runner(state).is_some();
    }
    runtime_installed(&state.db.root)
}

fn runtime_installed(root: &Path) -> bool {
    let dir = directory(root);
    supported()
        && reusable_runtime(&dir)
        && std::fs::read(dir.join("runner.py")).is_ok_and(|bytes| bytes == RUNNER)
}

fn reusable_runtime(dir: &Path) -> bool {
    let lib = if cfg!(windows) {
        dir.join("Lib/site-packages")
    } else {
        dir.join("lib/python3.12/site-packages")
    };
    python(dir).is_file()
        && dir.join("ready").is_file()
        && [
            "demucs/__init__.py",
            "torch/__init__.py",
            "soundfile.py",
            "safetensors/__init__.py",
        ]
        .iter()
        .all(|module| lib.join(module).is_file())
}

fn command(program: impl AsRef<OsStr>, args: &[OsString]) -> tokio::process::Command {
    let mut child = tokio::process::Command::new(program);
    child
        .args(args)
        .kill_on_drop(true)
        .env_remove("PYTHONPATH")
        .env_remove("PYTHONHOME")
        .env_remove("HF_TOKEN")
        .env_remove("HUGGING_FACE_HUB_TOKEN");
    #[cfg(windows)]
    child.creation_flags(0x08000000);
    child
}

#[derive(Debug, thiserror::Error)]
enum ProcessError {
    #[error("cancelled")]
    Cancelled,
    #[error("timed out")]
    TimedOut,
    #[error("{0}")]
    Exit(ExitStatus),
    #[error("{0}")]
    Io(#[from] io::Error),
}

impl ProcessError {
    fn localized(self, failed: &str, timed_out: &str) -> Error {
        match self {
            Self::Cancelled => Error::Cancelled,
            Self::TimedOut => message(timed_out),
            Self::Exit(_) | Self::Io(_) => message(failed),
        }
    }
}

fn open_log(root: &Path) -> io::Result<File> {
    let logs = root.join("logs");
    std::fs::create_dir_all(&logs)?;
    std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(logs.join("stem-separation.log"))
}

async fn run(
    mut command: tokio::process::Command,
    cancel: &CancellationToken,
    timeout: Duration,
    event: impl Fn(Value),
) -> std::result::Result<(), ProcessError> {
    if cancel.is_cancelled() {
        return Err(ProcessError::Cancelled);
    }
    let mut child = command.stdin(Stdio::piped()).spawn()?;
    // The adapter exits when it sees EOF on stdin. Keep the pipe open even when
    // stdout goes straight to the installation log and we wait on the child directly.
    let _lifeline = child.stdin.take();
    let wait = async {
        if let Some(stdout) = child.stdout.take() {
            let mut lines = BufReader::new(stdout).lines();
            while let Some(line) = lines.next_line().await? {
                if let Ok(value) = serde_json::from_str(&line) {
                    event(value);
                }
            }
        }
        child.wait().await
    };
    tokio::select! {
        biased;
        _ = cancel.cancelled() => { let _ = child.kill().await; Err(ProcessError::Cancelled) },
        result = tokio::time::timeout(timeout, wait) => match result {
            Ok(Ok(status)) if status.success() => Ok(()),
            Ok(Ok(status)) => Err(ProcessError::Exit(status)),
            Ok(Err(error)) => Err(error.into()),
            Err(_) => { let _ = child.kill().await; Err(ProcessError::TimedOut) },
        },
    }
}

async fn install_step(
    mut log: &File,
    name: &str,
    mut child: tokio::process::Command,
    cancel: &CancellationToken,
    timeout: Duration,
) -> std::result::Result<(), ProcessError> {
    writeln!(
        log,
        "[Demucs install] {name}: starting (limit {} s)",
        timeout.as_secs()
    )?;
    let start = Instant::now();
    child.stdout(log.try_clone()?).stderr(log.try_clone()?);
    let result = run(child, cancel, timeout, |_| {}).await;
    let outcome = match &result {
        Ok(()) => "completed".into(),
        Err(error) => error.to_string(),
    };
    let _ = writeln!(
        log,
        "[Demucs install] {name}: {outcome} after {:.1} s",
        start.elapsed().as_secs_f64()
    );
    result
}

fn python_candidates() -> &'static [(&'static str, &'static [&'static str])] {
    if cfg!(windows) {
        &[("py", &["-3.12"]), ("python3.12", &[])]
    } else if cfg!(target_os = "macos") {
        &[
            ("/opt/homebrew/bin/python3.12", &[]),
            ("/usr/local/bin/python3.12", &[]),
            ("python3.12", &[]),
        ]
    } else {
        &[("python3.12", &[])]
    }
}

async fn bootstrap(
    log: &File,
    env: &Path,
    cancel: &CancellationToken,
    candidates: &[(&str, &[&str])],
) -> Result<()> {
    let mut timed_out = false;
    for (program, flags) in candidates {
        let args: Vec<OsString> = flags
            .iter()
            .map(OsString::from)
            .chain(["-I", "-m", "venv", "--copies"].map(OsString::from))
            .chain([env.as_os_str().to_owned()])
            .collect();
        match install_step(
            log,
            &format!("Create Python 3.12 environment ({program})"),
            command(program, &args),
            cancel,
            Duration::from_secs(90),
        )
        .await
        {
            Ok(()) => return Ok(()),
            Err(ProcessError::Cancelled) => return Err(Error::Cancelled),
            Err(ProcessError::TimedOut) => timed_out = true,
            Err(_) => {}
        }
    }
    Err(message(if timed_out {
        "stem_engine_install_timeout"
    } else {
        "stem_python_missing"
    }))
}

async fn pip(
    log: &File,
    env: &Path,
    index: &str,
    packages: &[&str],
    cancel: &CancellationToken,
) -> Result<()> {
    let args: Vec<OsString> = [
        "-I",
        "-m",
        "pip",
        "--isolated",
        "--disable-pip-version-check",
        "--no-input",
        "--no-cache-dir",
        "install",
        "--progress-bar",
        "off",
        "--index-url",
        index,
    ]
    .into_iter()
    .chain(packages.iter().copied())
    .map(OsString::from)
    .collect();
    let mut child = command(python(env), &args);
    child.env(
        "PIP_CONFIG_FILE",
        if cfg!(windows) { "NUL" } else { "/dev/null" },
    );
    install_step(
        log,
        &format!("Install {}", packages.join(", ")),
        child,
        cancel,
        Duration::from_secs(1200),
    )
    .await
    .map_err(|error| error.localized("stem_engine_install_failed", "stem_engine_install_timeout"))
}

pub async fn install(
    state: &AppState,
    cancel: &CancellationToken,
    progress: impl Fn(DownloadProgress) + Send + Sync,
) -> Result<()> {
    if installed(state) {
        return Ok(());
    }
    if !external_python_required(state) {
        let transfer = state.runtime.transfer("engines", "pytorch")?;
        crate::engine_packages::install_background(state, "pytorch", cancel, progress).await?;
        drop(transfer);
        if bundled_runner(state).is_none() {
            return Err(message("stem_engine_install_failed"));
        }
        return Ok(());
    }
    let root = &state.db.root;
    crate::download::queue::external(
        "Demucs · Python",
        &directory(root),
        cancel,
        async |cancel| install_python(root, cancel, python_candidates()).await,
    )
    .await
}

async fn install_python(
    root: &Path,
    cancel: &CancellationToken,
    candidates: &[(&str, &[&str])],
) -> Result<()> {
    if !supported() {
        return Err(message("stem_platform_unsupported"));
    }
    if runtime_installed(root) {
        return Ok(());
    }
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    let target = directory(root);
    let home = target.parent().expect("runtime directory");
    std::fs::create_dir_all(home)?;
    let mut log = open_log(root)?;
    let reuse = reusable_runtime(&target);
    let operation = if reuse {
        "Verify existing"
    } else {
        "Install new"
    };
    writeln!(log, "[Demucs install] {operation} runtime")?;
    if !reuse {
        crate::download::ensure_space(home, 2 * 1024 * 1024 * 1024)?;
    }
    let staging = tempfile::Builder::new()
        .prefix(".install-")
        .tempdir_in(home)?;
    if reuse {
        // Validate the new adapter before replacing the installed one. A timed-out
        // or cancelled probe can then be retried with the same dependencies.
        let runner = staging.path().join("runner.py");
        std::fs::write(&runner, RUNNER)?;
        let result = probe(&log, &target, &runner, cancel).await;
        if matches!(result, Err(ProcessError::Exit(_))) {
            let _ = std::fs::remove_file(target.join("ready"));
        }
        result.map_err(probe_error)?;
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        crate::paths::write_private(&target.join("runner.py"), RUNNER)?;
        let _ = writeln!(log, "[Demucs install] Existing runtime verified");
        return Ok(());
    }
    let env = staging.path().join("runtime");
    bootstrap(&log, &env, cancel, candidates).await?;
    let index = if cfg!(target_os = "macos") {
        "https://pypi.org/simple/"
    } else {
        "https://download.pytorch.org/whl/cpu"
    };
    pip(
        &log,
        &env,
        index,
        &["torch==2.8.0", "torchaudio==2.8.0"],
        cancel,
    )
    .await?;
    pip(&log, &env, "https://pypi.org/simple/", PACKAGES, cancel).await?;
    std::fs::write(env.join("runner.py"), RUNNER)?;
    probe(&log, &env, &env.join("runner.py"), cancel)
        .await
        .map_err(probe_error)?;
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    std::fs::write(env.join("ready"), b"demucs 4.0.1")?;
    if target.exists() {
        std::fs::remove_dir_all(&target)?;
    }
    std::fs::rename(&env, target)?;
    let _ = writeln!(log, "[Demucs install] Runtime installed");
    Ok(())
}

async fn probe(
    log: &File,
    env: &Path,
    runner: &Path,
    cancel: &CancellationToken,
) -> std::result::Result<(), ProcessError> {
    install_step(
        log,
        "Probe Demucs runtime",
        adapter_command(env, runner, "probe", &[]),
        cancel,
        PROBE_TIMEOUT,
    )
    .await
}

fn probe_error(error: ProcessError) -> Error {
    error.localized("stem_engine_install_failed", "stem_engine_probe_timeout")
}

fn adapter_command(
    env: &Path,
    runner: &Path,
    action: &str,
    args: &[OsString],
) -> tokio::process::Command {
    let args: Vec<_> = [
        OsString::from("-I"),
        runner.as_os_str().to_owned(),
        action.into(),
    ]
    .into_iter()
    .chain(args.iter().cloned())
    .collect();
    let mut child = command(python(env), &args);
    child.env("MUSIC_STEM_LIFELINE", "1");
    child
}

pub async fn execute(
    state: &AppState,
    action: &str,
    args: &[OsString],
    cancel: &CancellationToken,
    timeout: Duration,
    event: impl Fn(Value),
    error: &'static str,
) -> Result<()> {
    if !installed(state) {
        return Err(message("stem_engine_missing"));
    }
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    let root = &state.db.root;
    let mut child = execution_command(state, action, args)?;
    child.stdout(Stdio::piped()).stderr(open_log(root)?);
    run(child, cancel, timeout, event)
        .await
        .map_err(|failure| failure.localized(error, "stem_engine_timeout"))
}

fn execution_command(
    state: &AppState,
    action: &str,
    args: &[OsString],
) -> Result<tokio::process::Command> {
    #[cfg(target_os = "macos")]
    if let Some(executable) = bundled_runner(state) {
        let mut child = crate::engine::process::plugin_command(&executable)?;
        child.arg(action).args(args).kill_on_drop(true);
        return Ok(child);
    }
    let env = directory(&state.db.root);
    Ok(adapter_command(&env, &env.join("runner.py"), action, args))
}

pub async fn check_weights(
    state: &AppState,
    weights: &Path,
    roles: &[&str],
    cancel: &CancellationToken,
) -> Result<()> {
    let local = if external_python_required(state) {
        None
    } else {
        let folder = tempfile::tempdir_in(&state.db.root)?;
        let path = folder.path().join("weights.safetensors");
        crate::download::ensure_space(folder.path(), weights.metadata()?.len())?;
        tokio::select! {
            _ = cancel.cancelled() => return Err(Error::Cancelled),
            copied = tokio::fs::copy(weights, &path) => { copied?; }
        }
        Some((folder, path))
    };
    let weights = local.as_ref().map_or(weights, |(_, path)| path.as_path());
    let args: Vec<_> = std::iter::once(weights.as_os_str().to_owned())
        .chain(roles.iter().map(OsString::from))
        .collect();
    execute(
        state,
        "check",
        &args,
        cancel,
        Duration::from_secs(120),
        |_| {},
        "stem_model_incompatible",
    )
    .await
}

#[cfg(all(test, unix))]
pub(super) fn test_runtime(root: &Path, prepared: &Path) -> Result<()> {
    let dir = directory(root);
    std::fs::create_dir_all(&dir)?;
    for entry in std::fs::read_dir(prepared)? {
        let entry = entry?;
        if !matches!(entry.file_name().to_str(), Some("runner.py" | "ready")) {
            std::os::unix::fs::symlink(entry.path(), dir.join(entry.file_name()))?;
        }
    }
    std::fs::write(dir.join("runner.py"), RUNNER)?;
    std::fs::write(dir.join("ready"), b"demucs 4.0.1")?;
    Ok(())
}
