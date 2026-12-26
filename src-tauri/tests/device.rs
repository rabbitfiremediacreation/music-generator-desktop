#![cfg(unix)]
#[path = "support/program.rs"]
mod program;

use music_generator::{
    engine::{
        backend_status::{BackendLog, BackendSession, ObservationState},
        device::{arguments, cpu_arguments, explain_silence},
        engine_path, Engine,
    },
    error::message,
    types::Settings,
};
use program::write_program;
use tokio_util::sync::CancellationToken;

#[tokio::test]
async fn cpu_selection_supports_both_engine_cli_generations() {
    let root = tempfile::tempdir().unwrap();
    let binary = root.path().join("engine");
    write_program(
        &binary,
        "#!/bin/sh\nprintf 'Usage: engine [--device NAME]\\n' >&2\nexit 1\n",
    );
    assert_eq!(
        cpu_arguments(&binary, &CancellationToken::new())
            .await
            .unwrap(),
        ["--device", "CPU"]
    );
    write_program(
        &binary,
        "#!/bin/sh\nprintf 'old engine --host --port\\n'\nexit 1\n",
    );
    assert!(cpu_arguments(&binary, &CancellationToken::new())
        .await
        .unwrap()
        .is_empty());
    let cancel = CancellationToken::new();
    cancel.cancel();
    assert!(cpu_arguments(&binary, &cancel).await.is_err());
}

#[tokio::test]
async fn only_older_gpus_on_windows_and_linux_clamp_hidden_states() {
    let root = tempfile::tempdir().unwrap();
    let binary = root.path().join("engine");
    write_program(&binary, "#!/bin/sh\necho '[--device NAME]'\n");
    let cancel = CancellationToken::new();
    for (os, older_gpus, gpu) in [
        ("windows", true, &["--clamp-fp16"][..]),
        ("linux", true, &["--clamp-fp16"]),
        ("macos", true, &[]),
        ("windows", false, &[]),
        ("linux", false, &[]),
        ("macos", false, &[]),
    ] {
        let start = |cpu| arguments(&binary, os, cpu, older_gpus, &cancel);
        assert_eq!(start(false).await.unwrap(), gpu);
        assert_eq!(start(true).await.unwrap(), ["--device", "CPU"]);
    }
}

#[tokio::test]
async fn engine_starts_log_device_and_switches_without_private_paths_or_backend_evidence() {
    let root = tempfile::tempdir().unwrap();
    let binary = engine_path(root.path());
    std::fs::create_dir_all(binary.parent().unwrap()).unwrap();
    write_program(&binary, "#!/bin/sh\nexit 1\n");
    let models = root.path().join("models");
    std::fs::create_dir_all(models.join("loras")).unwrap();
    let settings = Settings {
        models_dir: models.to_string_lossy().into_owned(),
        vae_chunk: Some(256),
        labs_older_gpus: true,
        ..Settings::default()
    };
    let logs = root.path().join("logs");
    let log = logs.join("ace-server.log");
    let session = BackendSession::new(BackendLog::capture(&log), None, None, false);

    let started = Engine::start(root.path(), &logs, &settings, &CancellationToken::new()).await;
    assert!(started.is_err());

    let text = std::fs::read_to_string(&log).unwrap();
    let line = text.lines().next().unwrap();
    let expected = if cfg!(target_os = "linux") {
        "[App] Starting engine on GPU: --max-batch 1 --vae-chunk 256 --clamp-fp16"
    } else if cfg!(target_arch = "x86_64") {
        "[App] Starting engine on CPU: --max-batch 1 --vae-chunk 256"
    } else {
        "[App] Starting engine on GPU: --max-batch 1 --vae-chunk 256"
    };
    assert_eq!(line, expected);
    let status = session.status();
    assert_eq!(status.synthesis.state, ObservationState::Unconfirmed);
    assert_eq!(status.synthesis.reason, None);
}

#[test]
fn silent_extensions_name_the_older_gpu_support_only_where_it_can_be_switched_on() {
    let silent = "extend_result_silent";
    let hint = "extend_result_silent_older_gpu";
    for (code, os, older_gpus, expected) in [
        (silent, "windows", false, hint),
        (silent, "linux", false, hint),
        (silent, "windows", true, silent),
        (silent, "macos", false, silent),
        (
            "extend_result_invalid",
            "windows",
            false,
            "extend_result_invalid",
        ),
    ] {
        let explained = explain_silence(message(code), os, older_gpus);
        assert_eq!(explained.to_string(), expected);
    }
}

#[tokio::test]
async fn a_hanging_device_probe_cannot_silently_select_the_gpu() {
    let root = tempfile::tempdir().unwrap();
    let binary = root.path().join("engine");
    write_program(&binary, "#!/bin/sh\nexec sleep 60\n");
    let error = cpu_arguments(&binary, &CancellationToken::new())
        .await
        .unwrap_err();
    assert!(error.to_string().contains("device detection timed out"));
}
