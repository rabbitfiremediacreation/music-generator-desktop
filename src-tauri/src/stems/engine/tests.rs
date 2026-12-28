use super::install::install_python;
use super::*;
use std::{fs, os::unix::fs::PermissionsExt};

const BOOTSTRAP: &str = r#"
for env do :; done
mkdir -p "$env/bin"
cp "$0" "$env/bin/python"
if [ -f "$0.fail-probe" ]; then touch "$env/bin/fail-probe"; fi
echo 'created test venv'
"#;

// Exercise the real installer and child-process handling without Python or downloads.
const PYTHON: &str = r#"#!/bin/sh
set -eu
bin=${0%/*}
if [ "$2" = '-m' ] && [ "$3" = 'pip' ]; then
    case "$*" in
        *torch==2.8.0*) echo 'torch installed' ;;
        *demucs==4.0.1*)
            lib="$bin/../lib/python3.12/site-packages"
            mkdir -p "$lib/demucs" "$lib/torch" "$lib/safetensors" "$lib/yaml"
            touch "$lib/demucs/__init__.py" "$lib/torch/__init__.py" \
                "$lib/safetensors/__init__.py" "$lib/soundfile.py" "$lib/yaml/__init__.py"
            echo 'demucs installed'
            echo 'pip diagnostic' >&2 ;;
        *) exit 2 ;;
    esac
elif [ "$3" = 'probe' ] && [ -f "$2" ]; then
    if [ -f "$bin/fail-probe" ]; then
        echo 'probe import failed' >&2
        exit 2
    fi
    if [ -f "$bin/hang-probe" ]; then
        read -r unused
        exit 2
    fi
    echo '{"engine":"demucs","version":"4.0.1","torch":"2.8.0"}'
    echo 'probe diagnostic' >&2
else
    exit 3
fi
"#;

async fn fresh_install(root: &Path, cancel: &CancellationToken) -> Result<()> {
    let fixture = root.join("python-fixture");
    fs::write(&fixture, PYTHON).unwrap();
    fs::set_permissions(&fixture, fs::Permissions::from_mode(0o700)).unwrap();
    let flags = ["-ec", BOOTSTRAP, fixture.to_str().unwrap()];
    install_cpu(root, cancel, &[("/bin/sh", &flags)]).await
}

async fn install_cpu(
    root: &Path,
    cancel: &CancellationToken,
    candidates: &[(&str, &[&str])],
) -> Result<()> {
    install_python(root, &directory(root), false, cancel, candidates).await
}

fn log(root: &Path) -> String {
    fs::read_to_string(root.join("logs/stem-separation.log")).unwrap()
}

#[tokio::test]
async fn fresh_install_probes_before_marking_ready_and_logs_all_steps() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    let cancel = CancellationToken::new();
    assert!(!runtime_installed(&directory(root)));

    fresh_install(root, &cancel).await.unwrap();

    assert!(runtime_installed(&directory(root)));
    let logs = log(root);
    let mut remaining = logs.as_str();
    for entry in [
        "Create Python 3.12 environment (/bin/sh): starting",
        "created test venv",
        "Install torch==2.8.0, torchaudio==2.8.0: starting",
        "torch installed",
        "Install demucs==4.0.1, safetensors==0.6.2, soundfile==0.13.1, PyYAML==6.0.3: starting",
        "demucs installed",
        "pip diagnostic",
        "Probe Demucs runtime: starting (limit 300 s)",
        r#"{"engine":"demucs","version":"4.0.1","torch":"2.8.0"}"#,
        "probe diagnostic",
        "Runtime installed",
    ] {
        remaining = remaining
            .split_once(entry)
            .unwrap_or_else(|| panic!("Missing {entry:?} in {logs}"))
            .1;
    }
    assert_eq!(fs::read_dir(root.join("stem-runtime")).unwrap().count(), 1);

    install_cpu(root, &cancel, &[]).await.unwrap();
    assert_eq!(log(root), logs);
}

#[tokio::test]
async fn failed_fresh_probe_logs_diagnostics_and_does_not_publish_the_runtime() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    fs::write(root.join("python-fixture.fail-probe"), b"").unwrap();
    let error = fresh_install(root, &CancellationToken::new())
        .await
        .unwrap_err();

    assert_eq!(error.to_string(), "stem_engine_install_failed");
    assert!(!directory(root).exists());
    assert_eq!(fs::read_dir(root.join("stem-runtime")).unwrap().count(), 0);
    let logs = log(root);
    assert!(logs.contains("probe import failed"));
    assert!(logs.contains("Probe Demucs runtime: exit status: 2"));
}

#[tokio::test]
async fn existing_runtime_can_retry_a_timed_out_probe_without_reinstalling() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    let cancel = CancellationToken::new();
    fresh_install(root, &cancel).await.unwrap();
    let env = directory(root);
    let runner = env.join("runner.py");
    fs::write(&runner, b"old adapter").unwrap();
    let hang = env.join("bin/hang-probe");
    fs::write(&hang, b"").unwrap();
    let log_before_probe = log(root).len();

    tokio::time::pause();
    let start = tokio::time::Instant::now();
    let error = install_cpu(root, &cancel, &[]).await.unwrap_err();
    assert!(start.elapsed() >= Duration::from_secs(300));
    tokio::time::resume();

    assert_eq!(error.to_string(), "stem_engine_probe_timeout");
    assert!(env.join("ready").is_file());
    assert_eq!(fs::read(&runner).unwrap(), b"old adapter");
    assert!(!runtime_installed(&directory(root)));
    assert!(log(root)[log_before_probe..].contains("Probe Demucs runtime: timed out"));

    fs::remove_file(&hang).unwrap();
    install_cpu(root, &cancel, &[]).await.unwrap();

    assert!(runtime_installed(&directory(root)));
    let logs = log(root);
    let repair_log = &logs[log_before_probe..];
    assert_eq!(repair_log.matches("starting (limit 300 s)").count(), 2);
    assert!(repair_log.contains("Existing runtime verified"));
    assert!(!repair_log.contains("Install torch"));
}

#[tokio::test(start_paused = true)]
async fn bootstrap_timeout_is_reported_as_an_installation_error() {
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    let cancel = CancellationToken::new();
    let flags = ["-c", "read -r unused"];

    let error = install_cpu(root, &cancel, &[("/bin/sh", &flags)])
        .await
        .unwrap_err();

    assert_eq!(error.to_string(), "stem_engine_install_timeout");
    assert!(log(root).contains("Create Python 3.12 environment (/bin/sh): timed out"));
    assert!(!runtime_installed(&directory(root)));
    assert_eq!(fs::read_dir(root.join("stem-runtime")).unwrap().count(), 0);
}

pub(in crate::stems) async fn install_runtime(root: &Path, resources: &Path) -> PathBuf {
    if cfg!(target_os = "macos") {
        let runner = resources.join(BUNDLED_ENTRY);
        let folder = runner.parent().unwrap();
        fs::create_dir_all(folder).unwrap();
        fs::write(&runner, []).unwrap();
        fs::write(folder.join("stem_runner.py"), RUNNER).unwrap();
        for (name, contents) in ADAPTERS {
            fs::write(folder.join(name), contents).unwrap();
        }
        folder.to_owned()
    } else {
        fresh_install(root, &CancellationToken::new())
            .await
            .unwrap();
        directory(root)
    }
}

#[tokio::test]
async fn separation_requires_a_model_with_the_runtime_and_stops_after_its_removal() {
    use crate::stems::{
        jobs, source,
        tests::{project_management::insert_job, state},
    };

    let root = tempfile::tempdir().unwrap();
    let resources = tempfile::tempdir().unwrap();
    let app = state(root.path(), resources.path().to_owned());
    let runtime = install_runtime(root.path(), resources.path()).await;
    let bytes = include_bytes!("../../../tests/fixtures/analysis/tone.flac");
    let source = source::upload(&app, "test.flac", bytes.to_vec())
        .await
        .unwrap();
    let id = insert_job(&app, &source.id, "done", false, "2026-01-01");
    let request = jobs::get(&app, &id).unwrap().request;
    assert_eq!(
        jobs::enqueue(&app, request.clone())
            .unwrap_err()
            .to_string(),
        "stem_model_missing"
    );
    fs::remove_dir_all(runtime).unwrap();
    assert_eq!(
        jobs::enqueue(&app, request).unwrap_err().to_string(),
        "stem_engine_missing"
    );
    assert_eq!(jobs::list(&app, None, None, None, 0).unwrap().len(), 1);
}

#[cfg(target_os = "linux")]
#[tokio::test]
async fn cpu_separation_cancels_the_child_without_switching_to_pytorch() {
    let dir = tempfile::tempdir().unwrap();
    let app = crate::stems::tests::native_fixture(dir.path());
    let cancel = CancellationToken::new();
    let script = r#"
        test "${GGML_VK_VISIBLE_DEVICES-unset}" = "" || exit 1
        test "$MUSIC_GENERATOR_STEM_CPU_THREADS" -gt 0 || exit 1
        echo '{"phase":"separating"}'
        read -r lifeline
    "#;
    let result = execute_native(
        &app,
        Path::new("/bin/sh"),
        &["-c".into(), script.into()],
        &cancel,
        Duration::from_secs(5),
        |event| {
            assert_eq!(event["phase"], "separating");
            cancel.cancel();
        },
        NativeTask::Separation,
    )
    .await;
    assert!(matches!(result, Err(Error::Cancelled)));
    assert!(!log(dir.path()).contains("PyTorch"));
}
