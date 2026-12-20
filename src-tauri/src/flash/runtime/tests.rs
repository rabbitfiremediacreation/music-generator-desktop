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
    for file in [
        layout.service(),
        layout.uv(),
        layout.environment().join("python"),
    ] {
        fs::write(file, b"x").unwrap();
    }
    let hash = format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(b"x"));
    activate(
        layout,
        &Ready {
            version: release::VERSION.into(),
            service_sha256: hash.clone(),
            uv_sha256: hash,
            python: "environment/python".into(),
        },
    )
    .unwrap();
}

#[tokio::test]
async fn an_interrupted_installation_is_not_installed_and_an_update_keeps_the_old_one() {
    let data = tempfile::tempdir().unwrap();
    let layout = Layout::new(data.path());
    let older = layout.runtimes().join("0.1.0");
    fs::create_dir_all(&older).unwrap();
    fs::create_dir_all(layout.runtime().join("downloads")).unwrap();
    fs::write(layout.service(), b"x").unwrap();
    assert!(!installed(data.path()));
    assert!(has_other_version(data.path()));

    publish(&layout);
    assert!(installed(data.path()));
    assert!(!older.exists());
    assert!(!layout.runtime().join("downloads").exists());

    fs::write(layout.service(), b"changed").unwrap();
    let damaged = verify(data.path(), &CancellationToken::new()).await;
    assert_eq!(damaged.unwrap_err().to_string(), "flash_runtime_damaged");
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
    assert!(!Layout::new(data.path()).runtimes().exists());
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

#[test]
fn a_setup_stopped_by_redirection_guard_asks_for_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let log = folder.path().join(LOG);
    for (content, expected) in [
        ("error: no space left", "flash_setup_failed"),
        ("cause: … (os error 448)", "flash_setup_redirected"),
    ] {
        fs::write(&log, content).unwrap();
        let error = setup_error(message("flash_setup_failed"), &log);
        assert_eq!(error.to_string(), expected);
    }
    assert!(matches!(
        setup_error(Error::Cancelled, &log),
        Error::Cancelled
    ));
}
