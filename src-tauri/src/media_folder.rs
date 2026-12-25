//! The folder for the large files behind songs: separated tracks and what Flash keeps for retakes.
//!
//! It is the data folder unless the user moves it, for example to an external drive. Library,
//! settings and engines always stay in the data folder.

use crate::{
    error::{message, Error, Result},
    folder_move::{relocation::Relocation, same_folder, Plan, Preview},
    import::ImportProgress,
    runtime::OperationKind,
    state::AppState,
    types::Settings,
};
use serde::Deserialize;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

pub(crate) mod commands;

const FLASH: &str = "flash";
const STEMS: &str = "stems";

/// A type of its own, so that no caller passes the data folder by mistake.
#[derive(Clone, Debug, PartialEq)]
pub struct MediaFolder(PathBuf);

impl MediaFolder {
    pub(crate) fn new(path: impl Into<PathBuf>) -> Self {
        Self(path.into())
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }

    pub(crate) fn stems(&self) -> PathBuf {
        self.0.join(STEMS)
    }

    pub(crate) fn flash(&self) -> PathBuf {
        self.0.join(FLASH)
    }

    pub(crate) fn flash_sessions(&self) -> PathBuf {
        self.flash().join("sessions")
    }

    pub(crate) fn flash_native_sessions(&self) -> PathBuf {
        self.flash().join("native-sessions")
    }

    /// Create `folder` inside the media folder, but never the media folder itself: without its
    /// drive the files would silently end up on another one.
    pub(crate) fn create(&self, folder: &Path) -> Result<()> {
        if !self.0.is_dir() {
            return Err(message("media_folder_missing"));
        }
        Ok(std::fs::create_dir_all(folder)?)
    }

    /// Relative paths of all finished media files. Hidden entries belong to interrupted jobs.
    fn files(&self) -> Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        for folder in [
            self.flash_sessions(),
            self.flash_native_sessions(),
            self.stems(),
        ] {
            self.collect(&folder, &mut files)?;
        }
        Ok(files)
    }

    /// Unreadable folders are an error: a move must not leave songs behind unnoticed.
    fn collect(&self, folder: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
        let entries = match std::fs::read_dir(folder) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            entries => entries?,
        };
        for entry in entries {
            let entry = entry?;
            let (path, kind) = (entry.path(), entry.file_type()?);
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            if kind.is_dir() {
                self.collect(&path, files)?;
            } else if kind.is_file() {
                files.extend(path.strip_prefix(&self.0).ok().map(Path::to_owned));
            }
        }
        Ok(())
    }
}

/// The folders that mark a media folder as taken. Startup removes tracks its library does not
/// know, so two libraries must never share one.
struct Claim {
    created: Vec<PathBuf>,
}

impl Claim {
    fn new(target: &MediaFolder) -> Result<Self> {
        let folders = [target.flash(), target.stems()];
        if folders
            .iter()
            .any(|folder| folder.symlink_metadata().is_ok())
        {
            return Err(message("media_folder_used"));
        }
        let mut claim = Self {
            created: Vec::new(),
        };
        for folder in folders {
            std::fs::create_dir(&folder).map_err(|_| message("path_access"))?;
            claim.created.push(folder);
        }
        Ok(claim)
    }

    fn keep(mut self) {
        self.created.clear();
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        for folder in &self.created {
            remove_empty_folders(folder);
        }
    }
}

#[derive(Deserialize)]
pub struct Request {
    /// Empty for the data folder.
    pub media_dir: String,
}

fn requested(state: &AppState, folder: &str) -> Result<PathBuf> {
    let target = match folder.trim() {
        "" => state.db.root.clone(),
        folder => PathBuf::from(folder),
    };
    if !target.is_absolute() {
        return Err(message("Select an absolute data folder"));
    }
    Ok(target)
}

/// Plan the move. Without the old folder only the way back to the data folder stays open.
fn plan(state: &AppState, target: &Path) -> Result<(MediaFolder, Plan)> {
    let old = state.db.media()?;
    if target != state.db.root && !old.0.is_dir() {
        return Err(message("media_folder_missing"));
    }
    let plan = Plan::new(old.files()?, &old.0, target)?;
    Ok((old, plan))
}

/// Describe what moving the media files to `folder` involves.
pub fn preview(state: &AppState, folder: &str) -> Result<Preview> {
    let target = requested(state, folder)?;
    let (old, plan) = plan(state, &target)?;
    Ok(plan.preview(&old.0, &target))
}

/// Move all media files into another folder and use it from now on.
///
/// Settings are saved only after every file arrived; a failed or cancelled move restores
/// the old folder.
pub async fn change(
    state: Arc<AppState>,
    request: Request,
    authorize: impl FnOnce(&Path) -> Result<()>,
    progress: impl Fn(ImportProgress) + Send + 'static,
) -> Result<Settings> {
    let operation = state.runtime.try_begin(OperationKind::ModelFolder)?;
    let target = requested(&state, &request.media_dir)?;
    let old = state.db.media()?;
    if same_folder(old.path(), &target) {
        return Err(message("media_folder_unchanged"));
    }
    if [old.flash(), old.stems()]
        .iter()
        .any(|managed| target.starts_with(managed))
    {
        return Err(message("media_folder_used"));
    }
    if state.db.busy()? {
        return Err(message(
            "Finish or cancel queued songs before changing folders",
        ));
    }
    std::fs::create_dir_all(&target).map_err(|_| message("path_access"))?;
    authorize(&target)?;
    state.stop_engine();
    let cancel = operation.cancellation();
    tokio::task::spawn_blocking(move || {
        let _operation = operation;
        let (old, plan) = plan(&state, &target)?;
        if !plan.preview(&old.0, &target).can_move {
            return Err(message("media_folder_space"));
        }
        let claim = (target != state.db.root)
            .then(|| Claim::new(&MediaFolder::new(&target)))
            .transpose()?;
        let relocation = Relocation::run(&old.0, &target, &plan, &cancel, &progress)?;
        if cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        let mut settings = state.db.settings()?;
        settings.media_dir = target.to_string_lossy().into();
        state.db.save_settings(&settings)?;
        if let Some(claim) = claim {
            claim.keep();
        }
        relocation.commit();
        release(&old);
        crate::sandbox::share_with_engines(&target);
        Ok(settings)
    })
    .await
    .map_err(|error| message(error.to_string()))?
}

/// Remove the empty folders of a former media folder, so that it can be chosen again.
fn release(old: &MediaFolder) {
    for folder in [
        old.stems(),
        old.flash_sessions(),
        old.flash_native_sessions(),
    ] {
        remove_empty_folders(&folder);
    }
    let _ = std::fs::remove_dir(old.flash());
}

/// Remove `folder` and everything below that holds no file. Links are never followed.
fn remove_empty_folders(folder: &Path) {
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            remove_empty_folders(&entry.path());
        }
    }
    let _ = std::fs::remove_dir(folder);
}

#[cfg(test)]
mod tests;
