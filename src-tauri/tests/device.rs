#![cfg(unix)]
#[path = "support/program.rs"]
mod program;

use music_generator::engine::device::{arguments, cpu_arguments};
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
async fn only_gpu_processes_on_windows_and_linux_clamp_hidden_states() {
    let root = tempfile::tempdir().unwrap();
    let binary = root.path().join("engine");
    write_program(&binary, "#!/bin/sh\necho '[--device NAME]'\n");
    for (os, gpu) in [
        ("windows", &["--clamp-fp16"][..]),
        ("linux", &["--clamp-fp16"]),
        ("macos", &[]),
    ] {
        let cancel = CancellationToken::new();
        assert_eq!(arguments(&binary, os, false, &cancel).await.unwrap(), gpu);
        assert_eq!(
            arguments(&binary, os, true, &cancel).await.unwrap(),
            ["--device", "CPU"]
        );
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
