use super::{
    adapter_command, bundled_runner, command, cuda_available, cuda_directory, cuda_installed,
    directory, external_python_required, installed, python, run, runtime_installed, supported,
    write_scripts,
};
use crate::{
    download::DownloadProgress,
    error::{message, Error, Result},
    state::AppState,
};
use std::{ffi::OsString, path::Path, time::Duration};
use tokio_util::sync::CancellationToken;

const PACKAGES: &[&str] = &[
    "demucs==4.0.1",
    "safetensors==0.6.2",
    "soundfile==0.13.1",
    "PyYAML==6.0.3",
];

// A cold import can scan newly installed native libraries before PyTorch starts.
const RUNTIME_PROBE_TIMEOUT: Duration = Duration::from_secs(120);

const CREATE_VENV: &str = r#"import os, sys, venv
if sys.version_info[:2] != (3, 12):
    sys.exit("Stem separation requires Python 3.12")
venv.EnvBuilder(with_pip=True, symlinks=False).create(os.path.realpath(sys.argv[1]))
"#;

async fn bootstrap(root: &Path, env: &Path, cancel: &CancellationToken) -> Result<()> {
    let candidates: &[(&str, &[&str])] = if cfg!(windows) {
        &[("py", &["-3.12"]), ("python3.12", &[]), ("python", &[])]
    } else if cfg!(target_os = "macos") {
        &[
            ("/opt/homebrew/bin/python3.12", &[]),
            ("/usr/local/bin/python3.12", &[]),
            ("python3.12", &[]),
        ]
    } else {
        &[("python3.12", &[])]
    };
    for (program, flags) in candidates {
        let args: Vec<OsString> = flags
            .iter()
            .map(OsString::from)
            .chain(["-I", "-c", CREATE_VENV].map(OsString::from))
            .chain([env.as_os_str().to_owned()])
            .collect();
        match run(
            root,
            command(program, &args),
            cancel,
            Duration::from_secs(90),
            |_| {},
            "stem_python_missing",
        )
        .await
        {
            Ok(()) => return Ok(()),
            Err(Error::Cancelled) => return Err(Error::Cancelled),
            Err(_) => {}
        }
    }
    Err(message("stem_python_missing"))
}

async fn pip(
    root: &Path,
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
    run(
        root,
        child,
        cancel,
        Duration::from_secs(1200),
        |_| {},
        "stem_engine_install_failed",
    )
    .await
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
        async |cancel| install_python(root, &target, cuda, cancel).await,
    )
    .await
}

async fn install_python(
    root: &Path,
    target: &Path,
    cuda: bool,
    cancel: &CancellationToken,
) -> Result<()> {
    if !supported() {
        return Err(message("stem_platform_unsupported"));
    }
    if runtime_installed(target) {
        return Ok(());
    }
    let probe = if cuda { "probe-cuda" } else { "probe" };
    let home = target.parent().expect("runtime directory");
    std::fs::create_dir_all(home)?;
    if python(target).is_file() && target.join("ready").is_file() {
        // Probe new adapters with the existing interpreter before publishing them.
        let staging = tempfile::tempdir_in(home)?;
        write_scripts(staging.path())?;
        match run(
            root,
            adapter_command(target, &staging.path().join("runner.py"), probe, &[]),
            cancel,
            RUNTIME_PROBE_TIMEOUT,
            |_| {},
            "stem_engine_install_failed",
        )
        .await
        {
            Ok(()) if !cancel.is_cancelled() => return write_scripts(target),
            Ok(()) | Err(Error::Cancelled) => return Err(Error::Cancelled),
            Err(_) => {}
        }
    }
    crate::download::ensure_space(home, if cuda { 16 } else { 2 } * 1024 * 1024 * 1024)?;
    let staging = tempfile::Builder::new()
        .prefix(".install-")
        .tempdir_in(home)?;
    let env = staging.path().join("runtime");
    bootstrap(root, &env, cancel).await?;
    let index = if cuda {
        "https://download.pytorch.org/whl/cu128"
    } else if cfg!(target_os = "macos") {
        "https://pypi.org/simple/"
    } else {
        "https://download.pytorch.org/whl/cpu"
    };
    pip(
        root,
        &env,
        index,
        &["torch==2.8.0", "torchaudio==2.8.0"],
        cancel,
    )
    .await?;
    pip(root, &env, "https://pypi.org/simple/", PACKAGES, cancel).await?;
    write_scripts(&env)?;
    run(
        root,
        adapter_command(&env, &env.join("runner.py"), probe, &[]),
        cancel,
        RUNTIME_PROBE_TIMEOUT,
        |_| {},
        "stem_engine_install_failed",
    )
    .await?;
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    std::fs::write(env.join("ready"), b"demucs 4.0.1")?;
    if target.exists() {
        std::fs::remove_dir_all(target)?;
    }
    std::fs::rename(&env, target)?;
    Ok(())
}
