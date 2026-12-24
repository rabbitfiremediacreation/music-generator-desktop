//! Removal of folders that an interrupted run left behind. Nothing here can fail the startup.
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Remove the real directories directly in `root` whose name marks them as abandoned.
pub(crate) fn remove(root: &Path, abandoned: impl Fn(&str) -> bool) {
    for path in subdirectories(root) {
        if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(&abandoned)
        {
            best_effort(&path, fs::remove_dir_all(&path));
        }
    }
}

/// List real directories only, so that links are never followed.
pub(crate) fn subdirectories(root: &Path) -> impl Iterator<Item = PathBuf> + '_ {
    let entries = if is_directory(root) {
        best_effort(root, fs::read_dir(root))
    } else {
        None
    };
    entries
        .into_iter()
        .flatten()
        .filter_map(|entry| best_effort(root, entry).map(|entry| entry.path()))
        .filter(|path| is_directory(path))
}

pub(crate) fn is_directory(path: &Path) -> bool {
    best_effort(path, path.symlink_metadata()).is_some_and(|metadata| {
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
            if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
                return false;
            }
        }
        metadata.is_dir()
    })
}

/// Log the affected path only, never what a file contains.
pub(crate) fn best_effort<T>(path: &Path, result: io::Result<T>) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(error) => {
            if error.kind() != io::ErrorKind::NotFound {
                tracing::warn!(path = %path.display(), %error, "Startup cleanup failed");
            }
            None
        }
    }
}
