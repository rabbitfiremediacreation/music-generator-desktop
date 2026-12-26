use crate::leftovers::{is_directory, remove, subdirectories};
use std::path::Path;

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
    remove(root, |name| name.starts_with(PREFIX));
}

#[cfg(test)]
mod tests;
