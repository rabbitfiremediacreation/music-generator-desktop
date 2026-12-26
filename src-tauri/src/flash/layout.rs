use super::{release, service::Engine, short_folder};
use crate::{db::Database, error::Result, media_folder::MediaFolder};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

/// Every file the optional engine writes. All of it is below one folder in the app's data
/// directory, except for the runtime on Windows, which needs a shorter path, and the sessions,
/// which the user can move to another drive.
#[derive(Clone)]
pub(crate) struct Layout {
    data: PathBuf,
    /// Where the sessions are.
    media: MediaFolder,
    /// The short folder, where this installation of the app has one.
    short: Option<PathBuf>,
    /// The one of `locations` that holds the runtime.
    runtimes: PathBuf,
}

impl Layout {
    pub fn new(data: &Path) -> Self {
        let local = std::env::var_os("LOCALAPPDATA");
        Self::with_short(data, short_folder::locate(cfg!(windows), local, data))
    }

    /// The layout with the sessions where the user of this library keeps them.
    pub fn for_library(db: &Database) -> Result<Self> {
        Ok(Self {
            media: db.media()?,
            ..Self::new(&db.root)
        })
    }

    /// Python environments cannot be moved, so a finished runtime is used where it is.
    pub(super) fn with_short(data: &Path, short: Option<PathBuf>) -> Self {
        let mut layout = Self {
            data: data.into(),
            media: MediaFolder::new(data),
            short: short.filter(|folder| short_folder::is_usable(folder)),
            runtimes: PathBuf::new(),
        }
        .for_installation();
        let finished = |folder: &PathBuf| ready_file(&folder.join(release::VERSION)).is_file();
        if let Some(folder) = layout.locations().into_iter().find(finished) {
            layout.runtimes = folder;
        }
        layout
    }

    /// The same folders with the runtime where a new one is installed.
    pub fn for_installation(self) -> Self {
        let runtimes = self.locations().swap_remove(0);
        Self { runtimes, ..self }
    }

    pub fn data(&self) -> &Path {
        &self.data
    }
    pub fn root(&self) -> PathBuf {
        self.data.join("flash")
    }
    pub fn consent(&self) -> PathBuf {
        self.root().join("consent.json")
    }
    /// Every folder that can hold runtimes, the preferred one first.
    pub fn locations(&self) -> Vec<PathBuf> {
        let regular = self.root().join("runtime");
        self.short.iter().cloned().chain([regular]).collect()
    }
    /// The folders of all versions in all locations, finished or not.
    pub fn versions(&self) -> Vec<PathBuf> {
        let entries = |folder| fs::read_dir(folder).into_iter().flatten().flatten();
        self.locations()
            .into_iter()
            .flat_map(entries)
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .map(|entry| entry.path())
            .collect()
    }
    pub fn runtime(&self) -> PathBuf {
        self.runtimes.join(release::VERSION)
    }
    /// Archives of the programs until they are unpacked.
    pub fn downloads(&self) -> PathBuf {
        self.runtime().join("downloads")
    }
    pub fn create_runtime(&self) -> io::Result<()> {
        if self.is_short() {
            short_folder::claim(&self.runtimes)?;
        }
        fs::create_dir_all(self.runtime())
    }
    /// Written last, so its presence means that the installation was finished.
    pub fn ready_file(&self) -> PathBuf {
        ready_file(&self.runtime())
    }
    fn is_short(&self) -> bool {
        self.short.as_ref() == Some(&self.runtimes)
    }
    /// The folders to look into, for display.
    pub fn folders(&self) -> Vec<PathBuf> {
        let short = self.is_short().then(|| self.runtimes.clone());
        let moved = (self.media != MediaFolder::new(&self.data)).then(|| self.media.flash());
        [self.root()]
            .into_iter()
            .chain(moved)
            .chain(short)
            .collect()
    }
    pub fn service(&self) -> PathBuf {
        self.runtime()
            .join(format!("acemusic{}", std::env::consts::EXE_SUFFIX))
    }
    pub fn uv(&self) -> PathBuf {
        self.runtime()
            .join(format!("uv{}", std::env::consts::EXE_SUFFIX))
    }
    /// Home of the managed Python. The short folder saves even this level.
    pub fn environment(&self) -> PathBuf {
        if self.is_short() {
            return self.runtime();
        }
        self.runtime().join("environment")
    }
    /// Audio, plans and intermediate results the service keeps for retakes.
    pub fn sessions(&self) -> PathBuf {
        self.media.flash_sessions()
    }
    /// The same for the app's own engine, whose files have another format.
    pub fn native_sessions(&self) -> PathBuf {
        self.media.flash_native_sessions()
    }
    /// Create the folder in which `engine` keeps its songs.
    pub(super) fn create_sessions(&self, engine: Engine) -> Result<()> {
        self.media.create(&engine.sessions(self))
    }
    /// Which service session belongs to which unfinished song.
    pub fn jobs(&self) -> PathBuf {
        self.root().join("jobs")
    }
    pub fn config(&self) -> PathBuf {
        self.root().join("config")
    }
    pub fn cache(&self) -> PathBuf {
        self.root().join("cache")
    }
    /// Empty working directory: upstream searches its ancestors for a source checkout.
    pub fn work(&self) -> PathBuf {
        self.root().join("work")
    }
    pub fn log(&self, name: &str) -> PathBuf {
        self.data.join("logs").join(name)
    }
}

fn ready_file(runtime: &Path) -> PathBuf {
    runtime.join("ready.json")
}

#[cfg(test)]
mod tests;
