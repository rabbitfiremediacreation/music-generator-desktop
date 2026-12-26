//! Files and folders the user chooses. The interface only learns keys and names, never paths.
use crate::{
    audio_import::AUDIO_EXTENSIONS,
    error::{message, Result},
};
use serde::Serialize;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::Mutex,
};
use uuid::Uuid;

/// Protects against choosing a whole disk by accident.
const MOST_FILES: usize = 500;

#[derive(Debug, Serialize)]
pub struct Chosen {
    pub id: Uuid,
    pub name: String,
}

/// The files of the last choice that are not imported yet.
#[derive(Default)]
pub(crate) struct ChosenFiles(Mutex<HashMap<Uuid, PathBuf>>);

impl ChosenFiles {
    /// Remember a new choice and forget the one before.
    pub(super) fn replace(&self, paths: Vec<PathBuf>) -> Vec<Chosen> {
        let mut files = self.0.lock().unwrap();
        files.clear();
        paths
            .into_iter()
            .map(|path| {
                let id = Uuid::new_v4();
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                let chosen = Chosen {
                    id,
                    name: name.into(),
                };
                files.insert(id, path);
                chosen
            })
            .collect()
    }

    pub(super) fn take(&self, id: Uuid) -> Result<PathBuf> {
        let path = self.0.lock().unwrap().remove(&id);
        path.ok_or_else(|| message("audio_read"))
    }
}

/// Every recording in `folder` and its subfolders by path. Links and hidden entries are left out.
pub(super) fn recordings_in(folder: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            if kind.is_dir() {
                folders.push(entry.path());
            } else if kind.is_file() && is_recording(&entry.path()) {
                found.push(entry.path());
            }
            if found.len() > MOST_FILES {
                return Err(message("training_too_many_files"));
            }
        }
    }
    found.sort();
    Ok(found)
}

fn is_recording(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            AUDIO_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str())
        })
}
