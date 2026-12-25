//! Small file operations that never leave a half written file under its final name.
use serde::Serialize;
use std::{
    ffi::OsStr,
    fs, io,
    path::{Path, PathBuf},
};

fn partial(path: &Path) -> PathBuf {
    let mut name = OsStr::new("partial-").to_owned();
    name.push(path.file_name().unwrap_or_default());
    path.with_file_name(name)
}

pub fn write_json(path: &Path, content: &impl Serialize) -> io::Result<()> {
    let partial = partial(path);
    fs::write(&partial, serde_json::to_vec(content)?)?;
    fs::rename(partial, path)
}

/// Give a file a second name. On another disk this takes a copy.
pub fn share(source: &Path, target: &Path) -> io::Result<()> {
    let partial = partial(target);
    remove_file(&partial)?;
    if fs::hard_link(source, &partial).is_err() {
        fs::copy(source, &partial)?;
    }
    fs::rename(partial, target)
}

pub fn remove_file(path: &Path) -> io::Result<()> {
    missing_is_fine(fs::remove_file(path))
}

/// Remove a folder and create it again.
pub fn empty_folder(path: &Path) -> io::Result<()> {
    remove_folder(path)?;
    fs::create_dir_all(path)
}

pub fn remove_folder(path: &Path) -> io::Result<()> {
    missing_is_fine(fs::remove_dir_all(path))
}

fn missing_is_fine(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}
