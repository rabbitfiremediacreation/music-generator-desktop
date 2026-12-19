use super::release;
use std::path::{Path, PathBuf};

/// Every file the optional engine writes, below one folder in the app's data directory.
#[derive(Clone)]
pub(crate) struct Layout {
    data: PathBuf,
}

impl Layout {
    pub fn new(data: &Path) -> Self {
        Self { data: data.into() }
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
    pub fn runtimes(&self) -> PathBuf {
        self.root().join("runtime")
    }
    pub fn runtime(&self) -> PathBuf {
        self.runtimes().join(release::VERSION)
    }
    pub fn service(&self) -> PathBuf {
        self.runtime()
            .join(format!("acemusic{}", std::env::consts::EXE_SUFFIX))
    }
    pub fn uv(&self) -> PathBuf {
        self.runtime()
            .join(format!("uv{}", std::env::consts::EXE_SUFFIX))
    }
    pub fn environment(&self) -> PathBuf {
        self.runtime().join("environment")
    }
    /// Audio, plans and intermediate results the service keeps for retakes.
    pub fn sessions(&self) -> PathBuf {
        self.root().join("sessions")
    }
    /// The same for the app's own engine, whose files have another format.
    pub fn native_sessions(&self) -> PathBuf {
        self.root().join("native-sessions")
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
