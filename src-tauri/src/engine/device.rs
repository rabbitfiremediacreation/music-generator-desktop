use crate::error::{message, Error, Result};
use std::{io::Write, path::Path, time::Duration};
use tokio_util::sync::CancellationToken;

/// Choose the device arguments of one engine process. With support for older graphics cards, GPU
/// runs on Windows and Linux keep hidden states within the FP16 range, because some cards overflow
/// there and return only silence.
pub async fn arguments(
    binary: &Path,
    os: &str,
    cpu: bool,
    older_gpus: bool,
    cancel: &CancellationToken,
) -> Result<Vec<String>> {
    if cpu {
        return cpu_arguments(binary, cancel).await;
    }
    Ok(if older_gpus && supports_older_gpus(os) {
        vec!["--clamp-fp16".into()]
    } else {
        Vec::new()
    })
}

fn supports_older_gpus(os: &str) -> bool {
    matches!(os, "windows" | "linux")
}

/// Record the requested device and switches in the engine's own log, which names its revision and
/// graphics card but not them. Users share this log, so callers must not pass any paths.
pub(super) fn log_start(log: &Path, cpu: bool, switches: &[String]) -> Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)?;
    let device = if cpu { "CPU" } else { "GPU" };
    writeln!(
        file,
        "[App] Starting engine on {device}: {}",
        switches.join(" ")
    )?;
    Ok(())
}

/// Point a silent extension to the support for older graphics cards where it is available but off.
pub fn explain_silence(error: Error, os: &str, older_gpus: bool) -> Error {
    match error {
        Error::Message(code)
            if code == "extend_result_silent" && !older_gpus && supports_older_gpus(os) =>
        {
            message("extend_result_silent_older_gpu")
        }
        error => error,
    }
}

// Older engines use GGML_BACKEND; newer engines also require an explicit device flag.
pub async fn cpu_arguments(binary: &Path, cancel: &CancellationToken) -> Result<Vec<String>> {
    if cancel.is_cancelled() {
        return Err(Error::Cancelled);
    }
    let mut command = super::process::probe_command(binary)?;
    if let Some(folder) = binary.parent() {
        command.current_dir(folder);
    }
    command
        .arg("--help")
        .kill_on_drop(true)
        .env("GGML_BACKEND", "CPU");
    #[cfg(windows)]
    command.creation_flags(0x08000000);
    let output = tokio::select! {
        _ = cancel.cancelled() => return Err(Error::Cancelled),
        output = tokio::time::timeout(Duration::from_secs(5), command.output()) => output,
    };
    let output = output.map_err(|_| {
        message("Language model device detection timed out. Retry the hardware test.")
    })??;
    let supported = {
        let help = format!(
            "{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        help.split_whitespace().any(|word| {
            let word = word.trim_matches(['[', ']', '(', ')', ',']);
            word == "--device" || word.starts_with("--device=")
        })
    };
    Ok(if supported {
        vec!["--device".into(), "CPU".into()]
    } else {
        Vec::new()
    })
}
