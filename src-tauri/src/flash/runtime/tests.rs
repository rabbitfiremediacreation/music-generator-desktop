use super::*;
use std::io::Write;

fn tar_gz(path: &Path, name: &str, content: &[u8]) {
    let file = fs::File::create(path).unwrap();
    let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::fast());
    let mut archive = tar::Builder::new(encoder);
    let mut header = tar::Header::new_gnu();
    header.set_size(content.len() as u64);
    header.set_mode(0o644);
    header.set_cksum();
    archive.append_data(&mut header, name, content).unwrap();
    archive.into_inner().unwrap().finish().unwrap();
}

#[test]
fn only_the_named_program_leaves_an_archive() {
    let root = tempfile::tempdir().unwrap();
    let archive = root.path().join("uv.tar.gz");
    let target = root.path().join("bin");
    tar_gz(&archive, "uv-aarch64-apple-darwin/uv", b"program");
    extract(&archive, "uv", &target).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"program");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            target.metadata().unwrap().permissions().mode() & 0o777,
            0o755
        );
    }

    let zipped = root.path().join("acemusic.zip");
    let mut zip = zip::ZipWriter::new(fs::File::create(&zipped).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("acemusic.exe", options).unwrap();
    zip.write_all(b"windows").unwrap();
    zip.finish().unwrap();
    extract(&zipped, "acemusic.exe", &target).unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"windows");

    let missing = extract(&archive, "acemusic", &target).unwrap_err();
    assert_eq!(missing.to_string(), "flash_package_invalid");
}

fn publish(layout: &Layout) {
    fs::create_dir_all(layout.environment()).unwrap();
    let python = layout.environment().join("python");
    for file in [layout.service(), layout.uv(), python.clone()] {
        fs::write(file, b"x").unwrap();
    }
    let hash = format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(b"x"));
    activate(
        layout,
        &Ready {
            version: release::VERSION.into(),
            service_sha256: hash.clone(),
            uv_sha256: hash,
            python: python.strip_prefix(layout.runtime()).unwrap().into(),
        },
    )
    .unwrap();
}

#[tokio::test]
async fn an_interrupted_installation_is_not_installed_and_an_update_keeps_the_old_one() {
    let data = tempfile::tempdir().unwrap();
    let layout = Layout::new(data.path());
    let older = layout.runtime().with_file_name("0.1.0");
    fs::create_dir_all(&older).unwrap();
    fs::create_dir_all(layout.runtime().join("downloads")).unwrap();
    fs::write(layout.service(), b"x").unwrap();
    assert!(!installed(data.path()));
    assert!(has_other_version(data.path()));

    publish(&layout);
    assert!(installed(data.path()));
    assert!(!older.exists());
    assert!(!layout.runtime().join("downloads").exists());

    #[cfg(not(windows))]
    {
        fs::write(layout.service(), b"changed").unwrap();
        let damaged = verify(data.path(), &CancellationToken::new()).await;
        assert_eq!(damaged.unwrap_err().to_string(), "flash_runtime_damaged");
    }
}

#[test]
fn removal_keeps_consent_sessions_and_foreign_files() {
    let data = tempfile::tempdir().unwrap();
    let layout = Layout::new(data.path());
    publish(&layout);
    consent::accept_for_test(data.path());
    fs::create_dir_all(layout.sessions()).unwrap();
    fs::write(data.path().join("song.wav"), b"song").unwrap();
    remove(data.path()).unwrap();
    assert!(!installed(data.path()));
    assert!(consent::ensure(PROVIDER, data.path()).is_ok());
    assert!(layout.sessions().is_dir());
    clear_sessions(data.path()).unwrap();
    assert!(!layout.sessions().exists());
    assert!(data.path().join("song.wav").is_file());
}

#[tokio::test]
async fn nothing_is_downloaded_without_consent() {
    let data = tempfile::tempdir().unwrap();
    let cancel = CancellationToken::new();
    for result in [
        install(data.path(), &cancel, |_| panic!("download started")).await,
        discard(data.path()),
    ] {
        assert_eq!(result.unwrap_err().to_string(), consent::REQUIRED);
    }
    assert!(Layout::new(data.path()).versions().is_empty());
}

#[cfg(windows)]
#[tokio::test]
async fn windows_installs_and_starts_nothing_but_still_removes_an_earlier_runtime() {
    let data = tempfile::tempdir().unwrap();
    let layout = Layout::new(data.path());
    consent::accept_for_test(data.path());
    let refused = install(data.path(), &CancellationToken::new(), |_| {
        panic!("download started")
    })
    .await;
    assert_eq!(refused.unwrap_err().to_string(), "flash_windows_on_hold");
    assert!(layout.versions().is_empty());

    publish(&layout);
    let verified = verify(data.path(), &CancellationToken::new()).await;
    assert_eq!(verified.unwrap_err().to_string(), "flash_windows_on_hold");
    fs::create_dir_all(layout.sessions()).unwrap();
    remove(data.path()).unwrap();
    clear_sessions(data.path()).unwrap();
    assert!(!installed(data.path()));
    assert!(!layout.sessions().exists());
}

/// The data directory and the short folder of a Windows user, both in `root`.
fn short_layout(root: &Path) -> Layout {
    Layout::with_short(&root.join("data"), Some(root.join("mg-flash")))
}

#[test]
fn a_finished_runtime_in_the_data_directory_stays_in_use() {
    let root = tempfile::tempdir().unwrap();
    let earlier = Layout::with_short(&root.path().join("data"), None);
    publish(&earlier);

    let layout = short_layout(root.path());
    assert!(ready(&layout).is_some());
    assert_eq!(layout.service(), earlier.service());
    assert_eq!(layout.environment(), earlier.environment());
    assert!(other_versions(&layout).is_empty());

    let next = layout.for_installation();
    next.create_runtime().unwrap();
    publish(&next);
    let layout = short_layout(root.path());
    assert!(ready(&layout).is_some());
    assert_eq!(layout.service(), next.service());
}

#[test]
fn leftovers_in_the_data_directory_make_room_for_the_short_folder() {
    let root = tempfile::tempdir().unwrap();
    let earlier = Layout::with_short(&root.path().join("data"), None);
    fs::create_dir_all(earlier.environment()).unwrap();
    fs::write(earlier.service(), b"x").unwrap();
    let older = earlier.runtime().with_file_name("0.1.0");
    fs::create_dir_all(&older).unwrap();

    let layout = short_layout(root.path()).for_installation();
    assert_eq!(other_versions(&layout), std::slice::from_ref(&older));
    layout.create_runtime().unwrap();
    discard_leftovers(&layout);
    assert!(!earlier.runtime().exists());
    assert!(layout.runtime().is_dir());
    assert!(older.is_dir(), "an update keeps the old version until then");

    publish(&layout);
    assert!(!older.exists());
    assert!(ready(&short_layout(root.path())).is_some());
}

#[test]
fn both_locations_count_and_are_removed() {
    let root = tempfile::tempdir().unwrap();
    let earlier = Layout::with_short(&root.path().join("data"), None);
    fs::create_dir_all(earlier.runtime()).unwrap();
    fs::write(earlier.service(), [0; 1000]).unwrap();
    let layout = short_layout(root.path()).for_installation();
    layout.create_runtime().unwrap();
    let marker = runtime_bytes(&layout) - 1000;
    fs::write(layout.service(), [0; 500]).unwrap();
    assert_eq!(runtime_bytes(&layout), 1500 + marker);

    remove_runtimes(&layout).unwrap();
    for folder in layout.locations() {
        assert!(!folder.exists(), "{}", folder.display());
    }
}

#[cfg(unix)]
#[test]
fn removal_spares_the_target_when_the_runtime_folder_is_a_link() {
    let root = tempfile::tempdir().unwrap();
    let outside = root.path().join("outside");
    fs::create_dir_all(outside.join("songs")).unwrap();
    let layout = short_layout(root.path());
    fs::create_dir_all(layout.root()).unwrap();
    let link = layout.root().join("runtime");
    std::os::unix::fs::symlink(&outside, &link).unwrap();
    remove_runtimes(&layout).unwrap();
    assert!(link.symlink_metadata().is_err());
    assert!(outside.join("songs").is_dir());
}

#[cfg(unix)]
#[test]
fn removal_never_follows_a_link() {
    let root = tempfile::tempdir().unwrap();
    let outside = root.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("song.wav"), b"song").unwrap();
    let layout = short_layout(root.path()).for_installation();
    layout.create_runtime().unwrap();
    for link in [
        layout.runtime().join("link"),
        layout.runtime().with_file_name("0.1.0"),
    ] {
        std::os::unix::fs::symlink(&outside, link).unwrap();
    }
    remove_runtimes(&layout).unwrap();
    assert!(!layout.runtime().exists());
    assert!(outside.join("song.wav").is_file());
}

#[cfg(unix)]
#[tokio::test]
async fn cancelling_the_setup_ends_the_programs_it_started() {
    let data = tempfile::tempdir().unwrap();
    let file = data.path().join("alive");
    let mut command = std::process::Command::new("/bin/sh");
    command
        .args(["-c", "(sleep 1; touch \"$0\") & wait"])
        .arg(&file);
    let cancel = CancellationToken::new();
    let stop = async {
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        cancel.cancel();
    };
    let (result, ()) = tokio::join!(run(command, &cancel), stop);
    assert!(matches!(result, Err(Error::Cancelled)));
    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
    assert!(!file.exists());
}
