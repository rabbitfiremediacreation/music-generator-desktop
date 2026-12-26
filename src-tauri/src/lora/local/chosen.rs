//! The adapter files the user chose. They may be links, as in the Hugging Face cache, and
//! another program may still be writing to them.
use super::{base::Base, CONFIG, WEIGHTS};
use crate::{
    error::{message, Error, Result},
    lora::{hub::MAX_CONFIG, tensors::invalid},
};
use serde_json::Value;
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    time::SystemTime,
};

/// Names that say nothing about the adapter, so its folder names it.
const COMMON_NAMES: [&str; 2] = [WEIGHTS, "pytorch_lora_weights.safetensors"];
const LONGEST_NAME: usize = 100;
/// Stands for weights that come without a PEFT configuration.
const NO_CONFIG: &[u8] = b"{}";

/// A regular file and what changes as soon as something writes to it.
#[derive(PartialEq)]
struct Original {
    path: PathBuf,
    bytes: u64,
    modified: SystemTime,
}

impl Original {
    /// Nothing is opened here: opening a pipe would wait for its writer. `None` stands for
    /// anything but a regular file or a link to one.
    fn find(path: PathBuf) -> std::io::Result<Option<Self>> {
        let metadata = path.metadata()?;
        Ok(match metadata.is_file() {
            true => Some(Self {
                bytes: metadata.len(),
                modified: metadata.modified()?,
                path,
            }),
            false => None,
        })
    }

    fn is_unchanged(&self) -> bool {
        matches!(Self::find(self.path.clone()), Ok(Some(now)) if now == *self)
    }
}

pub(super) struct Chosen {
    weights: Original,
    /// The configuration file, if one belongs to the weights.
    configured: Option<Original>,
    pub config: Vec<u8>,
    pub name: String,
    pub base: Base,
}

impl Chosen {
    /// Read a `.safetensors` file or a folder with one, by the rules of the official runtime.
    /// Files the engines could not use are refused before anything is copied.
    pub fn open(path: &Path) -> Result<Self> {
        let path = match path.is_dir() {
            true => weights_in(path)?,
            false => path.to_owned(),
        };
        let configured = match path.ends_with(WEIGHTS) {
            true => Some(configuration(path.with_file_name(CONFIG))?),
            false => None,
        };
        let (configured, config) = match configured {
            Some((file, config)) => (Some(file), config),
            None => (None, NO_CONFIG.into()),
        };
        let name = name_of(&path);
        let weights = Original::find(path)
            .map_err(|_| message("path_access"))?
            .ok_or_else(invalid)?;
        let base = Base::of(&weights.path, &parsed(&config)?).map_err(readable_source)?;
        let chosen = Self {
            name,
            weights,
            configured,
            config,
            base,
        };
        chosen
            .verify(chosen.weights())
            .map_err(readable_source)
            .map(|()| chosen)
    }

    pub fn weights(&self) -> &Path {
        &self.weights.path
    }

    /// Check `weights`, the original or a copy, together with the configuration.
    pub fn verify(&self, weights: &Path) -> Result<()> {
        self.base.verify(weights, &parsed(&self.config)?)
    }

    /// Check a copy against the installed model it belongs to.
    pub fn ensure_fits(&self, models: &Path, weights: &Path) -> Result<()> {
        let config = parsed(&self.config)?;
        self.base.ensure_fits(models, weights, &config)
    }

    /// Refuse a copy whose originals were written to since they were opened: it may mix two
    /// versions, and its checksum would not tell.
    pub fn ensure_unchanged(&self) -> Result<()> {
        let mut originals = std::iter::once(&self.weights).chain(&self.configured);
        originals
            .all(Original::is_unchanged)
            .then_some(())
            .ok_or_else(|| message("flash_lora_changing"))
    }
}

/// The chosen file itself could not be read.
fn readable_source(error: Error) -> Error {
    match error {
        Error::Io(_) => message("path_access"),
        error => error,
    }
}

fn parsed(config: &[u8]) -> Result<Value> {
    serde_json::from_slice(config).map_err(|_| no_configuration())
}

fn no_configuration() -> Error {
    message("flash_lora_config_missing")
}

/// Read the configuration at `path`, which is small in every real adapter.
fn configuration(path: PathBuf) -> Result<(Original, Vec<u8>)> {
    let file = Original::find(path)
        .ok()
        .flatten()
        .filter(|file| file.bytes <= MAX_CONFIG as u64)
        .ok_or_else(no_configuration)?;
    let mut config = Vec::new();
    File::open(&file.path)
        .and_then(|source| source.take(MAX_CONFIG as u64).read_to_end(&mut config))
        .map_err(|_| no_configuration())?;
    Ok((file, config))
}

/// The one adapter in a folder. Standard names win over other files.
fn weights_in(folder: &Path) -> Result<PathBuf> {
    let files: Vec<_> = std::fs::read_dir(folder)
        .map_err(|_| message("path_access"))?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|kind| kind == "safetensors"))
        .collect();
    let standard = |path: &&PathBuf| COMMON_NAMES.iter().any(|name| path.ends_with(name));
    let named: Vec<_> = files.iter().filter(standard).collect();
    match (named.as_slice(), files.as_slice()) {
        ([one], _) => Ok((*one).clone()),
        ([], [one]) => Ok(one.clone()),
        _ => Err(message("flash_lora_choose_file")),
    }
}

fn name_of(weights: &Path) -> String {
    let common = COMMON_NAMES.iter().any(|name| weights.ends_with(name));
    let name = match common {
        true => weights.parent().and_then(Path::file_name),
        false => weights.file_stem(),
    };
    readable(&name.unwrap_or_default().to_string_lossy())
}

pub(super) fn readable(name: &str) -> String {
    let name: String = name
        .chars()
        .filter(|character| !character.is_control())
        .take(LONGEST_NAME)
        .collect();
    match name.trim() {
        "" => "LoRA".into(),
        name => name.into(),
    }
}

#[cfg(test)]
mod tests;
