//! The weights in the models folder of the app that a training needs.
use crate::failure::{Code, Failure};
use std::path::{Path, PathBuf};

/// The original of the trained weights. The app finds the model family of an adapter with it.
pub const REPOSITORY: &str = "ACE-Music/acestep-v15-sft";
pub const REVISION: &str = "c410d249e71ea9385a7b586865e65b1473e1098d";

pub struct Base {
    pub decoder: PathBuf,
    pub audio_encoder: PathBuf,
    pub text_encoder: PathBuf,
}

/// Names and sizes from `models/catalog.json`.
const DECODER: (&str, u64) = ("acestep-v15-sft-BF16.gguf", 4_791_642_016);
const AUDIO_ENCODER: (&str, u64) = ("vae-BF16.gguf", 337_420_928);
const TEXT_ENCODER: (&str, u64) = ("Qwen3-Embedding-0.6B-Q8_0.gguf", 784_144_960);

impl Base {
    /// Find the files. The app has compared their checksums before, so their sizes are enough.
    pub fn find(folder: &Path) -> Result<Self, Failure> {
        let find = |(name, bytes): (&str, u64)| {
            let path = folder.join(name);
            match path.metadata() {
                Ok(file) if file.is_file() && file.len() == bytes => Ok(path),
                Ok(file) if file.is_file() => Err(Failure::new(Code::BaseMismatch)),
                _ => Err(Failure::new(Code::BaseMissing)),
            }
        };
        Ok(Self {
            decoder: find(DECODER)?,
            audio_encoder: find(AUDIO_ENCODER)?,
            text_encoder: find(TEXT_ENCODER)?,
        })
    }
}
