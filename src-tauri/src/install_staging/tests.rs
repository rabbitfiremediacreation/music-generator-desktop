use super::*;
use std::fs;

#[test]
fn removes_only_abandoned_install_directories() {
    let data = tempfile::tempdir().unwrap();
    let abandoned = [
        "stem-runtime/.install-36p3EQ/runtime/Lib/site-packages",
        "stem-runtime/.install-3Yx1bB",
        "engines/v1/pytorch/.install-123abc/engine",
        "engines/v1/retired-package/.install-456def/engine",
    ];
    for path in abandoned {
        let directory = data.path().join(path);
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("partial"), b"staged").unwrap();
    }

    let preserved = [
        "stem-runtime/demucs-4.0.1/ready",
        "stem-runtime/demucs-4.0.1-cu128/ready",
        "stem-runtime/.install-file",
        "engines/v1/pytorch/current.json",
        "engines/v1/pytorch/01234567-89ab-4def-8123-456789abcdef/engine/runner",
        "engines/v1/pytorch/downloads/hash/package.zip.part",
        "engines/v1/pytorch/downloads/.install-nested/package.zip.part",
        "other/.install-123abc/keep",
    ];
    for path in preserved {
        let file = data.path().join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, b"keep").unwrap();
    }

    cleanup_stale(data.path());
    cleanup_stale(data.path());

    for path in [
        "stem-runtime/.install-36p3EQ",
        "stem-runtime/.install-3Yx1bB",
        "engines/v1/pytorch/.install-123abc",
        "engines/v1/retired-package/.install-456def",
    ] {
        assert!(!data.path().join(path).exists(), "{path} survived cleanup");
    }
    for path in preserved {
        assert_eq!(fs::read(data.path().join(path)).unwrap(), b"keep");
    }
}

#[cfg(unix)]
#[test]
fn skips_symbolic_links_at_every_level() {
    use std::os::unix::fs::symlink;

    let data = tempfile::tempdir().unwrap();
    let outside = tempfile::tempdir().unwrap();
    let staged = outside.path().join(".install-123abc");
    let version = outside.path().join("v1/pytorch/.install-123abc");
    let package = outside.path().join("pytorch/.install-123abc");
    fs::create_dir(&staged).unwrap();
    fs::create_dir_all(&version).unwrap();
    fs::create_dir_all(&package).unwrap();

    for path in [
        "stem-runtime",
        "engines",
        "engines/v1",
        "engines/v1/pytorch",
        "stem-runtime/.install-linked",
    ] {
        let link = data.path().join(path);
        fs::create_dir_all(link.parent().unwrap()).unwrap();
        symlink(outside.path(), &link).unwrap();
        cleanup_stale(data.path());
        assert!(link.symlink_metadata().unwrap().is_symlink());
        assert!(staged.is_dir());
        assert!(version.is_dir());
        assert!(package.is_dir());
        fs::remove_file(link).unwrap();
    }
}
