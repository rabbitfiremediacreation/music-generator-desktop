use crate::{
    error::{message, Result},
    manifest::Model,
    types::Settings,
    verification::ModelVerifier,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const FOLDER: &str = "vision";

#[derive(Deserialize)]
pub struct Manifest {
    pub repository: String,
    pub revision: String,
    pub model: Model,
    pub projector: Model,
}

#[derive(Serialize)]
pub struct Status {
    files: [Model; 2],
    estimated_bytes: u64,
    local_bytes: u64,
    pub download_bytes: u64,
    present: bool,
    pub verified: bool,
    pub enabled: bool,
    pub runtime_available: bool,
}

impl Manifest {
    pub fn files(&self) -> [&Model; 2] {
        [&self.model, &self.projector]
    }

    pub fn relative_paths(&self) -> [PathBuf; 2] {
        self.files().map(|m| Path::new(FOLDER).join(&m.file))
    }

    /// Only follow the user-selected root, never links inside the managed folder.
    pub fn check_paths(&self, root: &Path) -> Result<()> {
        use std::{fs::Metadata, io::ErrorKind};
        fn check(path: &Path, valid: fn(&Metadata) -> bool) -> Result<()> {
            match path.symlink_metadata() {
                Ok(metadata) if valid(&metadata) => Ok(()),
                Ok(_) => Err(message("vision_unsafe_path")),
                Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
                Err(error) => Err(error.into()),
            }
        }
        check(root, Metadata::is_dir)?;
        for model in self.files() {
            check(&root.join(&model.file), Metadata::is_file)?;
            check(
                &root.join(format!("{}.part", model.file)),
                Metadata::is_file,
            )?;
        }
        Ok(())
    }

    pub fn status(
        &self,
        settings: &Settings,
        resources: &Path,
        verifier: &ModelVerifier,
    ) -> Status {
        let root = Path::new(&settings.models_dir).join(FOLDER);
        let estimated_bytes = self.files().iter().map(|m| m.estimated_bytes).sum();
        let mut status = Status {
            files: [self.model.clone(), self.projector.clone()],
            estimated_bytes,
            local_bytes: 0,
            download_bytes: estimated_bytes,
            present: false,
            verified: false,
            enabled: false,
            runtime_available: executable(resources).is_file(),
        };
        if self.check_paths(&root).is_err() {
            return status;
        }
        status.verified = true;
        for model in self.files() {
            let path = root.join(&model.file);
            let existing = path.symlink_metadata().ok().filter(|m| m.is_file());
            let partial = root
                .join(format!("{}.part", model.file))
                .symlink_metadata()
                .ok()
                .filter(|m| m.is_file());
            status.present |= existing.is_some() || partial.is_some();
            status.verified &= existing
                .as_ref()
                .is_some_and(|m| m.len() == model.estimated_bytes)
                && verifier.is_verified(&path, &model.sha256);
            let partial = partial.map_or(0, |m| m.len());
            status.local_bytes = status
                .local_bytes
                .saturating_add(existing.as_ref().map_or(0, |m| m.len()))
                .saturating_add(partial);
            status.download_bytes -= if existing.is_some() {
                model.estimated_bytes
            } else {
                partial.min(model.estimated_bytes)
            };
        }
        status.enabled = settings.vision_enabled && status.verified;
        status
    }
}

pub fn manifest() -> Manifest {
    serde_json::from_str(include_str!("../../../models/vision-model.json"))
        .expect("embedded vision model")
}

pub fn executable(resources: &Path) -> PathBuf {
    resources.join("engine/title").join(if cfg!(windows) {
        "music-vision.exe"
    } else {
        "music-vision"
    })
}
