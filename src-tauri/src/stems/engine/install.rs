use super::{
    adapter_command, bundled_runner, cuda_available, cuda_directory, cuda_installed, directory,
    external_python_required, installed, open_log, python, python_command, reusable_runtime, run,
    runtime_installed, supported, write_scripts, ProcessError,
};
use crate::{
    download::DownloadProgress,
    error::{message, Error, Result},
    state::AppState,
};
use std::{
    ffi::OsString,
    fs::File,
    io::Write,
    path::Path,
    time::{Duration, Instant},
};
use tokio_util::sync::CancellationToken;

const PACKAGES: &[&str] = &[
    "demucs==4.0.1",
    "safetensors==0.6.2",
    "soundfile==0.13.1",
    "PyYAML==6.0.3",
];

// A cold import can scan newly installed native libraries before PyTorch starts.
const RUNTIME_PROBE_TIMEOUT: Duration = Duration::from_secs(300);

const CREATE_VENV: &str = r#"import os, sys, venv
if sys.version_info[:2] != (3, 12):
    sys.exit("Stem separation requires Python 3.12")
venv.EnvBuilder(with_pip=True, symlinks=False).create(os.path.realpath(sys.argv[1]))
"#;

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
        &[("py", &["-3.12"]), ("python3.12", &[]), ("python", &[])]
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
            .chain(["-I", "-c", CREATE_VENV].map(OsString::from))
            .chain([env.as_os_str().to_owned()])
            .collect();
        match install_step(
            log,
            &format!("Create Python 3.12 environment ({program})"),
            python_command(program, &args),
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
    let mut child = python_command(python(env), &args);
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
    if installed(state) && !cuda_update_pending(state) {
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
    let cuda = cuda_update_pending(state);
    install_external(&state.db.root, cuda, cancel).await
}

fn cuda_update_pending(state: &AppState) -> bool {
    cuda_available()
        && cuda_directory(&state.db.root).join("ready").is_file()
        && !cuda_installed(state)
}

pub async fn install_cuda(state: &AppState, cancel: &CancellationToken) -> Result<()> {
    if !cuda_available() {
        return Err(message("stem_backend_unavailable"));
    }
    install_external(&state.db.root, true, cancel).await
}

async fn install_external(root: &Path, cuda: bool, cancel: &CancellationToken) -> Result<()> {
    let target = if cuda {
        cuda_directory(root)
    } else {
        directory(root)
    };
    crate::download::queue::external(
        if cuda {
            "PyTorch · CUDA 12.8"
        } else {
            "PyTorch · CPU"
        },
        &target,
        cancel,
        async |cancel| install_python(root, &target, cuda, cancel, python_candidates()).await,
    )
    .await
}

pub(super) async fn install_python(
    root: &Path,
    target: &Path,
    cuda: bool,
    cancel: &CancellationToken,
    candidates: &[(&str, &[&str])],
) -> Result<()> {
    if !supported() {
        return Err(message("stem_platform_unsupported"));
    }
    if runtime_installed(target) {
        return Ok(());
    }
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    let probe = if cuda { "probe-cuda" } else { "probe" };
    let home = target.parent().expect("runtime directory");
    std::fs::create_dir_all(home)?;
    let mut log = open_log(root)?;
    let reuse = reusable_runtime(target);
    let operation = if reuse {
        "Verify existing"
    } else {
        "Install new"
    };
    writeln!(log, "[Demucs install] {operation} runtime")?;
    if !reuse {
        crate::download::ensure_space(home, if cuda { 16 } else { 2 } * 1024 * 1024 * 1024)?;
    }
    let staging = tempfile::Builder::new()
        .prefix(crate::install_staging::PREFIX)
        .tempdir_in(home)?;
    if reuse {
        // Validate the new adapters before replacing the installed scripts.
        write_scripts(staging.path())?;
        let result = probe_runtime(&log, target, staging.path(), probe, cancel).await;
        if matches!(result, Err(ProcessError::Exit(_))) {
            let _ = std::fs::remove_file(target.join("ready"));
        }
        result.map_err(probe_error)?;
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        write_scripts(target)?;
        let _ = writeln!(log, "[Demucs install] Existing runtime verified");
        return Ok(());
    }
    let env = staging.path().join("runtime");
    bootstrap(&log, &env, cancel, candidates).await?;
    let index = if cuda {
        "https://download.pytorch.org/whl/cu128"
    } else if cfg!(target_os = "macos") {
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
    write_scripts(&env)?;
    probe_runtime(&log, &env, &env, probe, cancel)
        .await
        .map_err(probe_error)?;
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    std::fs::write(env.join("ready"), b"demucs 4.0.1")?;
    if target.exists() {
        std::fs::remove_dir_all(target)?;
    }
    std::fs::rename(&env, target)?;
    let _ = writeln!(log, "[Demucs install] Runtime installed");
    Ok(())
}

async fn probe_runtime(
    log: &File,
    env: &Path,
    scripts: &Path,
    action: &str,
    cancel: &CancellationToken,
) -> std::result::Result<(), ProcessError> {
    install_step(
        log,
        "Probe Demucs runtime",
        adapter_command(env, &scripts.join("runner.py"), action, &[]),
        cancel,
        RUNTIME_PROBE_TIMEOUT,
    )
    .await
}

fn probe_error(error: ProcessError) -> Error {
    error.localized("stem_engine_install_failed", "stem_engine_probe_timeout")
}
