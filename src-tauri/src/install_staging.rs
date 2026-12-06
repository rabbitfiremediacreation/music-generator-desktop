use std::{
    fs, io,
    path::{Path, PathBuf},
};

pub(crate) const PREFIX: &str = ".install-";
pub(crate) const STEM_RUNTIME_DIR: &str = "stem-runtime";
pub(crate) const ENGINE_PACKAGES_DIR: &str = "engines";
pub(crate) const ENGINE_PACKAGES_VERSION: &str = "v1";

/// Recover abandoned staging directories before startup publishes application state.
pub(crate) fn cleanup_stale(data: &Path) {
    cleanup_directory(&data.join(STEM_RUNTIME_DIR));

    let engines = data.join(ENGINE_PACKAGES_DIR);
    if is_directory(&engines) {
        for package in subdirectories(&engines.join(ENGINE_PACKAGES_VERSION)) {
            cleanup_directory(&package);
        }
    }
}

fn cleanup_directory(root: &Path) {
    for path in subdirectories(root) {
        if path
            .file_name()
            .is_some_and(|name| name.as_encoded_bytes().starts_with(PREFIX.as_bytes()))
        {
            best_effort(&path, fs::remove_dir_all(&path));
        }
    }
}

fn subdirectories(root: &Path) -> impl Iterator<Item = PathBuf> + '_ {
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

fn is_directory(path: &Path) -> bool {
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

fn best_effort<T>(path: &Path, result: io::Result<T>) -> Option<T> {
    match result {
        Ok(value) => Some(value),
        Err(error) => {
            if error.kind() != io::ErrorKind::NotFound {
                tracing::warn!(path = %path.display(), %error, "Install staging cleanup failed");
            }
            None
        }
    }
}

#[cfg(test)]
mod tests;
