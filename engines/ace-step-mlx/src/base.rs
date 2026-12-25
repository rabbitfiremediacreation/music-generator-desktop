//! The weights in the models folder of the app that a training needs.

use anyhow::{bail, Result};
use std::path::{Path, PathBuf};
use training_kit::events::{Code, Failure};

/// The original of the trained weights. The app finds the model family of an adapter with it.
pub const REPOSITORY: &str = "ACE-Music/acestep-v15-sft";
pub const REVISION: &str = "c410d249e71ea9385a7b586865e65b1473e1098d";

/// Names and sizes from `models/catalog.json`.
const DECODER: (&str, u64) = ("acestep-v15-sft-BF16.gguf", 4_791_642_016);
const AUDIO_ENCODER: (&str, u64) = ("vae-BF16.gguf", 337_420_928);
const TEXT_ENCODER: (&str, u64) = ("Qwen3-Embedding-0.6B-Q8_0.gguf", 784_144_960);

#[derive(Debug)]
pub struct Base {
    pub decoder: PathBuf,
    pub audio_encoder: PathBuf,
    pub text_encoder: PathBuf,
}

/// The app has compared the checksums before, so name and size are enough.
fn find(folder: &Path, (name, bytes): (&str, u64)) -> Result<PathBuf> {
    let path = folder.join(name);
    match path.metadata() {
        Ok(file) if file.is_file() && file.len() == bytes => Ok(path),
        Ok(file) if file.is_file() => bail!(Failure::from(Code::BaseMismatch)),
        _ => bail!(Failure::from(Code::BaseMissing)),
    }
}

impl Base {
    pub fn find(folder: &Path) -> Result<Self> {
        Ok(Self {
            decoder: find(folder, DECODER)?,
            audio_encoder: find(folder, AUDIO_ENCODER)?,
            text_encoder: find(folder, TEXT_ENCODER)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::fs::{self, File};

    #[test]
    fn names_and_sizes_are_those_of_the_catalog() {
        let catalog = include_str!("../../../models/catalog.json");
        let catalog: Value = serde_json::from_str(catalog).unwrap();
        let models = catalog["models"].as_array().unwrap();
        for (name, bytes) in [DECODER, AUDIO_ENCODER, TEXT_ENCODER] {
            let model = models.iter().find(|model| model["file"] == name).unwrap();
            assert_eq!(model["estimated_bytes"], bytes, "{name}");
        }
    }

    #[test]
    fn a_missing_and_a_changed_file_are_told_apart() {
        let folder = std::env::temp_dir().join(format!("ace-base-{}", std::process::id()));
        let code = || {
            let error = Base::find(&folder).unwrap_err();
            error.downcast_ref::<Failure>().unwrap().code
        };
        assert_eq!(code(), Code::BaseMissing);
        fs::create_dir_all(&folder).unwrap();
        for (name, bytes) in [DECODER, AUDIO_ENCODER, TEXT_ENCODER] {
            let file = File::create(folder.join(name)).unwrap();
            file.set_len(bytes).unwrap();
        }
        assert!(Base::find(&folder).is_ok());
        fs::write(folder.join(TEXT_ENCODER.0), "other").unwrap();
        assert_eq!(code(), Code::BaseMismatch);
        fs::remove_dir_all(folder).unwrap();
    }
}
