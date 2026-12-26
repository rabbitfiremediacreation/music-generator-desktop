//! The models that can be trained, and the weights in the models folder of the app this needs.

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use training_kit::events::{Code, Failure};

/// A model whose adapters this program trains. Its sizes come from its file.
#[derive(Debug)]
pub struct Model {
    /// Its family in `models/catalog.json`, which a request chooses it by.
    family: &'static str,
    /// The original of its weights. The app finds the model family of an adapter with it.
    pub repository: &'static str,
    pub revision: &'static str,
    decoder: (&'static str, u64),
}

/// The first one is meant by requests that name none.
pub static MODELS: [Model; 2] = [
    Model {
        family: "acestep-v15-sft",
        repository: "ACE-Music/acestep-v15-sft",
        revision: "c410d249e71ea9385a7b586865e65b1473e1098d",
        decoder: ("acestep-v15-sft-BF16.gguf", 4_791_642_016),
    },
    Model {
        family: "acestep-v15-xl-sft",
        repository: "ACE-Music/acestep-v15-xl-sft",
        revision: "d06de46b4622f781cf07f4a013a67d591ca52819",
        decoder: ("acestep-v15-xl-sft-BF16.gguf", 9_978_530_784),
    },
];

/// Names and sizes from `models/catalog.json`. All models share these files.
const AUDIO_ENCODER: (&str, u64) = ("vae-BF16.gguf", 337_420_928);
const TEXT_ENCODER: (&str, u64) = ("Qwen3-Embedding-0.6B-Q8_0.gguf", 784_144_960);

impl Model {
    /// The model a request names.
    pub fn find(family: Option<&str>) -> Result<&'static Self> {
        let Some(family) = family else {
            return Ok(&MODELS[0]);
        };
        let model = MODELS.iter().find(|model| model.family == family);
        model.context(Failure::from(Code::InvalidRequest))
    }
}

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
    pub fn find(folder: &Path, model: &Model) -> Result<Self> {
        Ok(Self {
            decoder: find(folder, model.decoder)?,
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
        let entry = |name| models.iter().find(|model| model["file"] == name).unwrap();
        for (name, bytes) in [AUDIO_ENCODER, TEXT_ENCODER] {
            assert_eq!(entry(name)["estimated_bytes"], bytes, "{name}");
        }
        for model in &MODELS {
            let (name, bytes) = model.decoder;
            assert_eq!(entry(name)["estimated_bytes"], bytes, "{name}");
            assert_eq!(entry(name)["family"], model.family);
        }
    }

    #[test]
    fn a_request_chooses_a_known_model_or_none() {
        let family = |name| Model::find(name).map(|model| model.family);
        assert_eq!(family(None).unwrap(), "acestep-v15-sft");
        let xl = "acestep-v15-xl-sft";
        assert_eq!(family(Some(xl)).unwrap(), xl);
        let error = family(Some("acestep-v15-xl-turbo")).unwrap_err();
        let failure = error.downcast_ref::<Failure>().unwrap();
        assert_eq!(failure.code, Code::InvalidRequest);
    }

    #[test]
    fn a_missing_and_a_changed_file_are_told_apart() {
        let folder = std::env::temp_dir().join(format!("ace-base-{}", std::process::id()));
        let [standard, xl] = &MODELS;
        let code = |model| {
            let error = Base::find(&folder, model).unwrap_err();
            error.downcast_ref::<Failure>().unwrap().code
        };
        assert_eq!(code(standard), Code::BaseMissing);
        fs::create_dir_all(&folder).unwrap();
        for (name, bytes) in [standard.decoder, AUDIO_ENCODER, TEXT_ENCODER] {
            let file = File::create(folder.join(name)).unwrap();
            file.set_len(bytes).unwrap();
        }
        assert!(Base::find(&folder, standard).is_ok());
        assert_eq!(code(xl), Code::BaseMissing);
        fs::write(folder.join(TEXT_ENCODER.0), "other").unwrap();
        assert_eq!(code(standard), Code::BaseMismatch);
        fs::remove_dir_all(folder).unwrap();
    }
}
