use super::{
    install::{activate, fetch_archive, install_archive, install_from_url, remove},
    *,
};
use crate::error::Error;
use sha2::{Digest, Sha256};
use std::io::Write;
use tokio_util::sync::CancellationToken;

fn archive(data: &Path, revision: &str, executable: &[u8]) -> (Package, PathBuf) {
    let path = data.join(format!("{revision}.zip"));
    let mut archive = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    archive
        .start_file(
            ACE_ENTRY,
            zip::write::SimpleFileOptions::default().unix_permissions(0o755),
        )
        .unwrap();
    archive.write_all(executable).unwrap();
    archive.finish().unwrap();
    let bytes = fs::read(&path).unwrap();
    (
        Package {
            id: "ace-step".into(),
            executable: ACE_ENTRY.into(),
            additional_executables: Vec::new(),
            revision: revision.into(),
            file: format!("{revision}.zip"),
            sha256: format!("{:x}", Sha256::digest(&bytes)),
            bytes: bytes.len() as u64,
            unpacked_bytes: executable.len() as u64,
        },
        path,
    )
}

#[tokio::test]
async fn repacked_engine_with_the_same_revision_needs_no_update() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path();
    let (mut installed, zip) = archive(data, "before", b"runner");
    installed.revision = "upstream:build".into();
    fs::create_dir_all(installed.root(data)).unwrap();
    let token = CancellationToken::new();
    install_archive(&installed, data, zip.clone(), &token)
        .await
        .unwrap();

    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&zip)
        .unwrap();
    let mut archive = zip::ZipWriter::new_append(file).unwrap();
    archive
        .set_comment("Repacked for another desktop release")
        .unwrap();
    archive.finish().unwrap();
    let bytes = fs::read(&zip).unwrap();
    let available = Package {
        sha256: format!("{:x}", Sha256::digest(&bytes)),
        bytes: bytes.len() as u64,
        ..installed.clone()
    };
    assert_ne!(installed.sha256, available.sha256);
    let resources = data.join("app");
    let engine_status = |package: &Package| {
        serde_json::to_value(status::package_status(package, &resources, data, &[])).unwrap()
    };
    let status = engine_status(&available);
    assert_eq!(status["installed"], true);
    assert_eq!(status["update_available"], false);
    assert_eq!(status["installed_version"], status["available_version"]);
    assert!(fetch_archive(&available, data, "", &token, |_| {})
        .await
        .unwrap()
        .is_none());

    let next_build = Package {
        revision: "upstream:next-build".into(),
        ..installed
    };
    assert_eq!(engine_status(&next_build)["update_available"], true);
}

#[tokio::test]
async fn shared_pytorch_requires_both_runners_before_retiring_old_packages() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path();
    let (mut package, zip) = archive(data, "shared", b"mimetic runner");
    package.id = "pytorch".into();
    let midi = TEXT2MIDI_ENTRY;
    package.additional_executables.push(midi.into());
    assert!(package.has_executable(Path::new(midi)));
    for (id, executable) in [("mimetic", ACE_ENTRY), ("text2midi", midi)] {
        let legacy = Package {
            id: id.into(),
            executable: executable.into(),
            additional_executables: Vec::new(),
            ..package.clone()
        };
        fs::create_dir_all(legacy.root(data)).unwrap();
        let staging = tempfile::tempdir_in(legacy.root(data)).unwrap();
        let runner = staging.path().join(executable);
        fs::create_dir_all(runner.parent().unwrap()).unwrap();
        fs::write(runner, id).unwrap();
        activate(&legacy, data, staging).unwrap();
    }
    fs::create_dir_all(package.root(data)).unwrap();
    let token = CancellationToken::new();
    assert!(install_archive(&package, data, zip.clone(), &token)
        .await
        .is_err());
    assert!(package.has_legacy_pytorch(data));
    assert!(package.update_available(data));
    assert!(package.installed(data).is_none());
    for (id, executable) in [("mimetic", ACE_ENTRY), ("text2midi", midi)] {
        let current = package
            .installed_resources(data, Path::new(executable))
            .unwrap();
        assert_eq!(fs::read_to_string(current.join(executable)).unwrap(), id);
    }

    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&zip)
        .unwrap();
    let mut writer = zip::ZipWriter::new_append(file).unwrap();
    writer
        .start_file(midi, zip::write::SimpleFileOptions::default())
        .unwrap();
    writer.write_all(b"midi runner").unwrap();
    writer.finish().unwrap();
    let bytes = fs::read(&zip).unwrap();
    package.bytes = bytes.len() as u64;
    package.sha256 = format!("{:x}", Sha256::digest(bytes));
    package.unpacked_bytes += b"midi runner".len() as u64;
    install_archive(&package, data, zip, &token).await.unwrap();
    let (_, installed) = package.installed(data).unwrap();
    assert!(installed.join(midi).is_file());
    assert!(!package.has_legacy_pytorch(data));
    assert!(!package.update_available(data));
    assert_eq!(
        package.installed_resources(data, Path::new(midi)),
        Some(installed.clone()),
    );
    package
        .additional_executables
        .push("engine/pytorch/stem-runner".into());
    assert_eq!(
        package.installed_resources(data, Path::new(midi)),
        Some(installed),
    );
    assert!(package
        .installed_resources(data, Path::new("engine/pytorch/stem-runner"))
        .is_none());
    let status = serde_json::to_value(status::package_status(
        &package,
        &data.join("app"),
        data,
        &[],
    ))
    .unwrap();
    assert_eq!(status["installed"], true);
    assert_eq!(status["update_available"], true);
    remove(&package, data).unwrap();
    assert!(package.installed(data).is_none());
    assert!(!package.update_available(data));
}

#[tokio::test]
async fn an_invalid_or_cancelled_update_keeps_the_previous_installation() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path();
    let (before, first) = archive(data, "before", b"previous");
    let (next, update) = archive(data, "next", b"replacement");
    fs::create_dir_all(before.root(data)).unwrap();
    let token = CancellationToken::new();
    install_archive(&before, data, first.clone(), &token)
        .await
        .unwrap();
    let (_, current) = before.installed(data).unwrap();

    assert_eq!(
        install_archive(&next, data, first, &token)
            .await
            .unwrap_err()
            .to_string(),
        "engine_package_invalid",
    );
    let cancelled = CancellationToken::new();
    cancelled.cancel();
    assert!(matches!(
        install_archive(&next, data, update.clone(), &cancelled).await,
        Err(Error::Cancelled)
    ));
    assert_eq!(fs::read(current.join(ACE_ENTRY)).unwrap(), b"previous");
    assert_eq!(before.installed(data).unwrap().1, current);
    assert_eq!(
        next.installed_resources(data, Path::new(ACE_ENTRY)),
        Some(current.clone()),
    );
    let resources = data.join("app");
    let status =
        serde_json::to_value(status::package_status(&next, &resources, data, &[])).unwrap();
    assert_eq!(status["installed"], true);
    assert_eq!(status["update_available"], true);
    assert_eq!(status["installed_version"]["revision"], "before");
    assert_eq!(status["available_version"]["revision"], "next");

    install_archive(&next, data, update, &token).await.unwrap();
    let (installed, active) = next.installed(data).unwrap();
    assert_eq!(installed.revision, "next");
    assert_eq!(fs::read(active.join(ACE_ENTRY)).unwrap(), b"replacement");
    assert_eq!(
        next.installed_resources(data, Path::new(ACE_ENTRY)),
        Some(active)
    );
    assert!(!current.exists());
}

#[test]
fn lists_packaged_audio_cpp_version_without_a_minimax_preview() {
    let root = tempfile::tempdir().unwrap();
    let resources = root.path().join("app");
    let profiles = crate::catalog::catalog().profiles;
    let runtime = &profiles
        .iter()
        .find(|profile| profile.selection.provider == "heartmula")
        .unwrap()
        .runtime;
    let (mut package, _) = archive(root.path(), "audio", b"payload");
    package.executable = runtime.packaged_entry().to_string_lossy().into_owned();
    package.revision = format!("{}:macos-plugin-v1", runtime.revision);
    let audio = serde_json::to_value(status::package_status(
        &package,
        &resources,
        root.path(),
        &profiles,
    ))
    .unwrap();
    assert_eq!(audio["available_version"]["tag"], "v0.9.7");
    assert!(audio["installed_version"].is_null());

    let inventory = serde_json::to_value(status::inventory(&resources, root.path())).unwrap();
    assert!(inventory
        .as_array()
        .unwrap()
        .iter()
        .all(|engine| engine["id"] != "minimax-music3"));
}

#[tokio::test]
async fn downloads_updates_and_removes_only_the_requested_engine() {
    use axum::{routing::get, Router};

    let root = tempfile::tempdir().unwrap();
    let data = root.path();
    let (before, first) = archive(data, "before", b"previous");
    let (next, update) = archive(data, "next", b"replacement");
    let first = fs::read(first).unwrap();
    let update = fs::read(update).unwrap();
    let server = Router::new()
        .route("/before.zip", get(move || async move { first }))
        .route("/next.zip", get(move || async move { update }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(listener, server).await.unwrap() });
    let models = data.join("models");
    fs::create_dir(&models).unwrap();
    fs::write(models.join("model.gguf"), b"weights").unwrap();
    let token = CancellationToken::new();

    for package in [&before, &next] {
        let url = format!("{origin}/{}", package.file);
        install_from_url(package, data, &url, &token, |_| {})
            .await
            .unwrap();
        let (installed, _) = package.installed(data).unwrap();
        assert_eq!(installed.revision, package.revision);
        assert_eq!(installed.sha256, package.sha256);
    }
    // Only the active payload and current.json remain after a successful update.
    assert_eq!(fs::read_dir(next.root(data)).unwrap().count(), 2);
    let (unpublished, _) = archive(data, "unpublished", b"unpublished");
    let unavailable = install_from_url(
        &unpublished,
        data,
        &format!("{origin}/{}", unpublished.file),
        &token,
        |_| {},
    )
    .await;
    assert_eq!(
        unavailable.unwrap_err().to_string(),
        "engine_package_unavailable"
    );
    assert_eq!(next.installed(data).unwrap().0.revision, next.revision);

    let mut other = before.clone();
    other.id = "other".into();
    fs::create_dir_all(other.root(data)).unwrap();
    fs::write(other.root(data).join("keep"), b"other engine").unwrap();
    remove(&next, data).unwrap();
    remove(&next, data).unwrap();
    assert!(next.installed(data).is_none());
    assert!(!next.root(data).exists());
    assert!(!next.removed_root(data).exists());
    assert!(other.root(data).join("keep").is_file());
    assert_eq!(fs::read(models.join("model.gguf")).unwrap(), b"weights");
    server.abort();
}

#[test]
fn a_package_without_its_second_program_is_not_installed() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path();
    let (mut package, _) = archive(data, "flash", b"unused");
    package.id = "flash-runtime".into();
    package.executable = "engine/flash-runtime/flash-service".into();
    package.additional_executables = vec!["engine/flash-runtime/flash-python".into()];
    fs::create_dir_all(package.root(data)).unwrap();
    let staging = tempfile::tempdir_in(package.root(data)).unwrap();
    fs::create_dir_all(staging.path().join("engine/flash-runtime")).unwrap();
    for entry in ["flash-service", "flash-python"] {
        fs::write(
            staging.path().join("engine/flash-runtime").join(entry),
            b"x",
        )
        .unwrap();
    }
    activate(&package, data, staging).unwrap();
    let (_, installed) = package.installed(data).unwrap();
    fs::remove_file(installed.join("engine/flash-runtime/flash-python")).unwrap();
    assert!(package.installed(data).is_none());
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn replacing_or_removing_a_package_first_stops_its_running_service() {
    let root = tempfile::tempdir().unwrap();
    let data = root.path();
    let db = crate::db::Database::open(data).unwrap();
    let state = AppState::new(db, data.join("app"));
    let (mut flash, zip) = archive(data, "flash", b"engine");
    flash.id = "flash-mlx".into();
    let (mut other, other_zip) = archive(data, "other", b"engine");
    other.id = "yue2".into();
    let import = |package: &Package, zip: &Path| {
        let (state, package, zip) = (&state, package.clone(), zip.to_owned());
        async move { import_archive(state, &package, zip, |_| {}).await }
    };
    import(&flash, &zip).await.unwrap();
    let (_, installed) = flash.installed(data).unwrap();
    let service = &state.flash.service;
    service.occupy(&installed.join(ACE_ENTRY));

    let generation = state.runtime.try_begin(OperationKind::Generation).unwrap();
    assert!(import(&flash, &zip).await.is_err());
    assert!(remove_stopped(&state, &flash).is_err());
    assert!(service.is_alive() && installed.is_dir());
    drop(generation);

    import(&other, &other_zip).await.unwrap();
    remove_stopped(&state, &other).unwrap();
    assert!(service.is_alive());

    import(&flash, &zip).await.unwrap();
    assert!(!service.is_running());
    let (_, installed) = flash.installed(data).unwrap();
    service.occupy(&installed.join(ACE_ENTRY));
    remove_stopped(&state, &flash).unwrap();
    assert!(!service.is_running() && !flash.root(data).exists());
}
