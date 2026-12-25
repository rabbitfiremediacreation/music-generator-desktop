//! The pinned release every adapter of this trainer belongs to. The Python trainer reads the
//! same description.

use super::{
    events::{Code, Failure},
    files,
};
use anyhow::{ensure, Result};
use serde::Deserialize;
use std::{collections::BTreeMap, path::Path};

const DESCRIPTION: &str =
    include_str!("../../../../scripts/desktop/training-runtime/ace-step/base.json");

pub const MODEL: &str = "acestep-v15-sft/model.safetensors";
pub const SILENCE: &str = "acestep-v15-sft/silence_latent.pt";
pub const ENCODER: &str = "vae/diffusion_pytorch_model.safetensors";
pub const READER: &str = "Qwen3-Embedding-0.6B/model.safetensors";
pub const TOKENIZER: &str = "Qwen3-Embedding-0.6B/tokenizer.json";

#[derive(Deserialize)]
struct Pin {
    bytes: u64,
    sha256: String,
}

#[derive(Deserialize)]
pub struct Release {
    pub repository: String,
    pub revision: String,
    files: BTreeMap<String, Pin>,
}

impl Release {
    pub fn pinned() -> Self {
        serde_json::from_str(DESCRIPTION).expect("the description is part of the program")
    }

    /// Accept only the reviewed files, because an adapter fits no other base.
    pub fn verify(&self, folder: &Path) -> Result<()> {
        let present = |name: &String| folder.join(name).is_file();
        ensure!(
            self.files.keys().all(present),
            Failure::from(Code::BaseMissing)
        );
        for (name, pin) in &self.files {
            let file = folder.join(name);
            let intact =
                file.metadata()?.len() == pin.bytes && files::checksum(&file)? == pin.sha256;
            ensure!(intact, Failure::from(Code::BaseMismatch));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_files_the_trainer_reads_are_pinned() {
        let release = Release::pinned();
        for name in [MODEL, SILENCE, ENCODER, READER, TOKENIZER] {
            assert!(release.files.contains_key(name), "{name}");
        }
    }

    #[test]
    fn a_missing_and_a_changed_file_are_told_apart() {
        let folder = std::env::temp_dir().join(format!("ace-base-{}", std::process::id()));
        let mut release = Release::pinned();
        release.files.retain(|name, _| name == SILENCE);
        let code = |result: Result<()>| result.unwrap_err().downcast_ref::<Failure>().unwrap().code;
        assert_eq!(code(release.verify(&folder)), Code::BaseMissing);
        std::fs::create_dir_all(folder.join(SILENCE).parent().unwrap()).unwrap();
        std::fs::write(folder.join(SILENCE), b"other").unwrap();
        assert_eq!(code(release.verify(&folder)), Code::BaseMismatch);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
