mod install;
pub use install::{install, install_cuda};

use super::copy;
use crate::{
    error::{message, Error, Result},
    install_staging::STEM_RUNTIME_DIR,
    state::AppState,
};
use serde_json::Value;
use std::{
    ffi::{OsStr, OsString},
    fs::File,
    io,
    path::{Path, PathBuf},
    process::{ExitStatus, Stdio},
    time::Duration,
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
pub(super) mod tests;

const RUNNER: &[u8] = include_bytes!("../../../scripts/desktop/stems-runtime/runner.py");
const ADAPTERS: &[(&str, &[u8])] = &[
    (
        "mega53.py",
        include_bytes!("../../../scripts/desktop/stems-runtime/mega53.py"),
    ),
    (
        "roformer.py",
        include_bytes!("../../../scripts/desktop/stems-runtime/roformer.py"),
    ),
];
const ADAPTER_LICENSE: &[u8] =
    include_bytes!("../../../scripts/desktop/stems-runtime/LICENSE.bs-roformer");

pub fn supported() -> bool {
    cfg!(any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(
            any(target_os = "linux", target_os = "windows"),
            target_arch = "x86_64"
        )
    ))
}

pub fn accelerator(state: &AppState) -> &'static str {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "mps"
    } else if runtime_installed(&cuda_directory(&state.db.root)) {
        "cuda"
    } else {
        "cpu"
    }
}

fn directory(root: &Path) -> PathBuf {
    root.join(STEM_RUNTIME_DIR).join("demucs-4.0.1")
}

fn cuda_directory(root: &Path) -> PathBuf {
    root.join(STEM_RUNTIME_DIR).join("demucs-4.0.1-cu128")
}

pub fn cuda_available() -> bool {
    cfg!(all(
        any(windows, target_os = "linux"),
        target_arch = "x86_64"
    )) && crate::hardware::inspect().has_nvidia()
}

pub fn cuda_installed(state: &AppState) -> bool {
    runtime_installed(&cuda_directory(&state.db.root))
}

fn script_matches(path: &Path, expected: &[u8]) -> bool {
    std::fs::read(path).is_ok_and(|bytes| bytes == expected)
}

fn scripts_ready(dir: &Path, entry: &str) -> bool {
    script_matches(&dir.join(entry), RUNNER)
        && ADAPTERS
            .iter()
            .all(|(file, contents)| script_matches(&dir.join(file), contents))
}

fn write_scripts(dir: &Path) -> Result<()> {
    for (file, bytes) in ADAPTERS {
        crate::paths::write_private(&dir.join(file), bytes)?;
    }
    crate::paths::write_private(&dir.join("LICENSE.bs-roformer"), ADAPTER_LICENSE)?;
    crate::paths::write_private(&dir.join("runner.py"), RUNNER)?;
    Ok(())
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
    (executable.is_file() && scripts_ready(executable.parent()?, "stem_runner.py"))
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
    runtime_installed(&directory(&state.db.root)) || cuda_installed(state)
}

fn runtime_installed(dir: &Path) -> bool {
    supported() && reusable_runtime(dir) && scripts_ready(dir, "runner.py")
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
            "yaml/__init__.py",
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

/// Python and its packages come from the system and from PyPI, not from the AppImage.
fn python_command(program: impl AsRef<OsStr>, args: &[OsString]) -> tokio::process::Command {
    let mut child = command(program, args);
    crate::appimage::use_system_libraries(child.as_std_mut());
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

fn adapter_command(
    env: &Path,
    script: &Path,
    action: &str,
    args: &[OsString],
) -> tokio::process::Command {
    let args: Vec<_> = [
        OsString::from("-I"),
        script.as_os_str().to_owned(),
        action.into(),
    ]
    .into_iter()
    .chain(args.iter().cloned())
    .collect();
    let mut child = python_command(python(env), &args);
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

// GGML spins between operations. Extra SMT threads barely improved HTDemucs throughput.
// Keep the launcher's previous four-thread budget when topology is unavailable.
#[cfg(any(test, not(target_os = "macos")))]
fn separation_threads(physical: Option<usize>, available: usize) -> usize {
    physical.unwrap_or(4).min(available).max(1)
}

pub(super) enum NativeTask {
    Separation,
    Voice,
}

pub(super) async fn execute_native(
    state: &AppState,
    launcher: &Path,
    args: &[OsString],
    cancel: &CancellationToken,
    timeout: Duration,
    event: impl Fn(Value),
    task: NativeTask,
) -> Result<()> {
    let error = match task {
        NativeTask::Separation => "stem_engine_failed",
        NativeTask::Voice => "stem_voice_failed",
    };
    #[cfg(target_os = "macos")]
    let mut child = crate::engine::process::plugin_command(launcher)?;
    #[cfg(not(target_os = "macos"))]
    let mut child = command(launcher, &[]);
    #[cfg(not(target_os = "macos"))]
    if matches!(task, NativeTask::Separation) {
        // GGML discovers devices even when the session explicitly requests CPU.
        child.env("GGML_VK_VISIBLE_DEVICES", "");
        let threads = separation_threads(
            sysinfo::System::new().physical_core_count(),
            std::thread::available_parallelism().map_or(4, usize::from),
        );
        // Older engine packages ignore the environment variable and retain their default.
        child.env("MUSIC_GENERATOR_STEM_CPU_THREADS", threads.to_string());
    } else {
        child.envs(
            crate::hardware::vulkan_environment()
                .iter()
                .map(|(name, value)| (name, value)),
        );
    }
    child
        .args(args)
        .kill_on_drop(true)
        .stdout(Stdio::piped())
        .stderr(open_log(&state.db.root)?);
    run(child, cancel, timeout, event)
        .await
        .map_err(|failure| failure.localized(error, "stem_engine_timeout"))
}

pub(super) fn note_native_fallback(state: &AppState, error: &Error) {
    use std::io::Write;
    if let Ok(mut log) = open_log(&state.db.root) {
        let _ = writeln!(
            log,
            "audio.cpp separation failed, switching to PyTorch: {error}"
        );
    }
}

pub(super) fn note_native_result(state: &AppState, native_used: bool, backend: &str) {
    use std::io::Write;
    if let Ok(mut log) = open_log(&state.db.root) {
        let engine = if native_used {
            "audio.cpp"
        } else {
            "audio.cpp -> PyTorch"
        };
        let _ = writeln!(log, "{engine} separation complete: backend={backend}");
    }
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
    let root = &state.db.root;
    let env = if cuda_installed(state) {
        cuda_directory(root)
    } else {
        directory(root)
    };
    Ok(adapter_command(&env, &env.join("runner.py"), action, args))
}

pub async fn check_weights(
    state: &AppState,
    profile: &super::model::Profile,
    weights: &Path,
    configuration: &Path,
    files: &[super::model::FilePin; 2],
    cancel: &CancellationToken,
) -> Result<()> {
    let local = if external_python_required(state) && !profile.is_mega53() {
        None
    } else {
        let folder = crate::work_folder::create(&state.db.root)?;
        let path = folder.path().join(
            weights
                .file_name()
                .ok_or_else(|| message("stem_model_path"))?,
        );
        crate::download::ensure_space(folder.path(), weights.metadata()?.len())?;
        if profile.is_mega53() {
            copy_verified_asset(weights, &path, &files[1].sha256, cancel).await?;
        } else {
            copy::file(weights, &path, cancel).await?;
        }
        Some((folder, path))
    };
    let weights = local.as_ref().map_or(weights, |(_, path)| path.as_path());
    let mut args = vec![weights.as_os_str().to_owned()];
    let action = if profile.is_mega53() {
        let (folder, _) = local.as_ref().expect("staged BS-RoFormer weights");
        let config = folder.path().join("model.yaml");
        copy_verified_asset(configuration, &config, &files[0].sha256, cancel).await?;
        args.push(config.into_os_string());
        "check-mega53"
    } else {
        "check"
    };
    args.extend(profile.roles.iter().map(OsString::from));
    execute(
        state,
        action,
        &args,
        cancel,
        Duration::from_secs(120),
        |_| {},
        "stem_model_incompatible",
    )
    .await
}

pub(super) async fn copy_verified_asset(
    src: &Path,
    dst: &Path,
    sha256: &str,
    cancel: &CancellationToken,
) -> Result<()> {
    copy::file(src, dst, cancel).await?;
    if crate::verification::hash_file_with_progress(dst, cancel, |_, _| {}).await? != sha256 {
        return Err(message("stem_model_damaged"));
    }
    Ok(())
}

#[cfg(all(test, unix))]
pub(super) fn test_runtime(root: &Path, prepared: &Path) -> Result<()> {
    let dir = directory(root);
    std::fs::create_dir_all(&dir)?;
    for entry in std::fs::read_dir(prepared)? {
        let entry = entry?;
        if !matches!(
            entry.file_name().to_str(),
            Some("runner.py" | "mega53.py" | "roformer.py" | "LICENSE.bs-roformer" | "ready")
        ) {
            std::os::unix::fs::symlink(entry.path(), dir.join(entry.file_name()))?;
        }
    }
    write_scripts(&dir)?;
    std::fs::write(dir.join("ready"), b"demucs 4.0.1")?;
    Ok(())
}

#[test]
fn separation_respects_physical_cores_and_process_limits() {
    assert_eq!(separation_threads(Some(2), 4), 2);
    assert_eq!(separation_threads(Some(8), 16), 8);
    assert_eq!(separation_threads(Some(8), 3), 3);
    assert_eq!(separation_threads(None, 12), 4);
    assert_eq!(separation_threads(None, 1), 1);
    assert_eq!(separation_threads(Some(0), 4), 1);
}

#[cfg(all(test, target_arch = "x86_64", any(windows, target_os = "linux")))]
#[test]
fn x64_keeps_installed_pytorch_and_cuda_as_the_default() {
    use crate::{stems::model, types::StemEngine};
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let app = super::tests::native_fixture(root);
    let mut settings = app.db.settings().unwrap();
    settings.stem_engine = StemEngine::AudioCpp;
    app.db.save_settings(&settings).unwrap();
    for (dir, device) in [(directory(root), "cpu"), (cuda_directory(root), "cuda")] {
        let lib = dir.join(if cfg!(windows) {
            "Lib/site-packages"
        } else {
            "lib/python3.12/site-packages"
        });
        for path in [
            "torch/__init__.py",
            "demucs/__init__.py",
            "safetensors/__init__.py",
            "soundfile.py",
            "yaml/__init__.py",
        ]
        .map(|file| lib.join(file))
        .into_iter()
        .chain([python(&dir), dir.join("ready")])
        {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, []).unwrap();
        }
        write_scripts(&dir).unwrap();
        let catalog = model::catalog(&app).unwrap();
        assert!(catalog.native_available && catalog.pytorch_available);
        assert_eq!(catalog.preferred_engine, StemEngine::Pytorch);
        assert_eq!(catalog.accelerator, device);
        assert_eq!(catalog.cuda_installed, device == "cuda");
        let child = execution_command(&app, "separate", &[]).unwrap();
        assert_eq!(child.as_std().get_program(), python(&dir));
        assert_eq!(app.db.settings().unwrap().stem_engine, StemEngine::AudioCpp);
    }
}
