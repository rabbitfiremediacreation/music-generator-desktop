//! A short home for the runtime on Windows. The publisher's setup nests folders so deeply that
//! below the data directory they exceed the 247 characters Windows allows by default.
use std::{
    ffi::OsString,
    fs, io,
    path::{Path, PathBuf},
};

/// Name of the app's data directory, the identifier in `tauri.conf.json`.
const IDENTIFIER: &str = "de.alphatester.music-generator";
const NAME: &str = "mg-flash";
/// Proves that the app created the folder, so nobody else's folder is ever changed or removed.
const OWNER: &str = "music-generator.txt";
const OWNER_TEXT: &str = "This folder holds the ACE Music v1 Flash runtime of Music Generator.\n\
    Remove it in the app under Settings > Engines.\n";

/// The short folder, only for the regular data directory: a second copy of the app with data
/// elsewhere must not share its runtime.
pub(super) fn locate(
    windows: bool,
    local_app_data: Option<OsString>,
    data: &Path,
) -> Option<PathBuf> {
    let local = PathBuf::from(local_app_data.filter(|_| windows)?);
    let regular = local.join(IDENTIFIER);
    regular
        .as_os_str()
        .eq_ignore_ascii_case(data)
        .then(|| local.join(NAME))
}

/// Whether the folder is free or already belongs to the app. Links lead elsewhere and never do.
pub(super) fn is_usable(folder: &Path) -> bool {
    match fs::symlink_metadata(folder) {
        Err(error) => error.kind() == io::ErrorKind::NotFound,
        Ok(metadata) => metadata.is_dir() && (folder.join(OWNER).is_file() || is_empty(folder)),
    }
}

fn is_empty(folder: &Path) -> bool {
    fs::read_dir(folder).is_ok_and(|mut entries| entries.next().is_none())
}

/// Create the folder and mark it as the app's own.
pub(super) fn claim(folder: &Path) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    fs::write(folder.join(OWNER), OWNER_TEXT)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOCAL: &str = r"C:\Users\frank\AppData\Local";

    fn regular() -> PathBuf {
        Path::new(LOCAL).join(IDENTIFIER)
    }

    #[test]
    fn the_identifier_is_the_one_of_the_app() {
        let configuration: serde_json::Value =
            serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
        assert_eq!(configuration["identifier"], IDENTIFIER);
    }

    #[test]
    fn only_the_regular_data_directory_on_windows_gets_the_short_folder() {
        let local = || Some(OsString::from(LOCAL));
        assert_eq!(
            locate(true, local(), &regular()),
            Some(Path::new(LOCAL).join(NAME))
        );
        assert_eq!(locate(false, local(), &regular()), None);
        assert_eq!(locate(true, None, &regular()), None);
        assert_eq!(locate(true, Some(OsString::new()), &regular()), None);
        for other in [r"D:\test\data", LOCAL] {
            assert_eq!(locate(true, local(), Path::new(other)), None, "{other}");
        }
        assert_eq!(locate(true, local(), &regular().join("copy")), None);
    }

    #[test]
    fn a_folder_of_someone_else_is_not_usable() {
        let root = tempfile::tempdir().unwrap();
        let folder = root.path().join(NAME);
        assert!(is_usable(&folder));
        fs::create_dir(&folder).unwrap();
        assert!(is_usable(&folder));
        fs::write(folder.join("theirs"), b"x").unwrap();
        assert!(!is_usable(&folder));
        claim(&folder).unwrap();
        assert!(is_usable(&folder));
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_not_usable() {
        let root = tempfile::tempdir().unwrap();
        let target = root.path().join("target");
        claim(&target).unwrap();
        let folder = root.path().join(NAME);
        std::os::unix::fs::symlink(&target, &folder).unwrap();
        assert!(!is_usable(&folder));
    }
}
