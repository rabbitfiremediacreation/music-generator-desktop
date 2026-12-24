use super::super::selection;
use crate::catalog::{Asset, Selection};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Folder of the converted files below the user's model folder.
const FOLDER: &str = "ace-music-flash-gguf/ecafd84bdfeb";

/// How the weights of language model and DiT are stored, named as in the files. The decoder is always `F32`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub enum Quantization {
    #[serde(rename = "Q8_0")]
    Q8,
    #[serde(rename = "Q6_K")]
    Q6,
    #[serde(rename = "Q5_K_M")]
    Q5,
    #[serde(rename = "BF16")]
    Bf16,
}

/// The three model files a song needs.
pub(super) struct Weights {
    pub language: PathBuf,
    pub dit: PathBuf,
    pub decoder: PathBuf,
}

impl Quantization {
    pub(super) const ALL: [Self; 4] = [Self::Bf16, Self::Q8, Self::Q6, Self::Q5];

    pub fn name(self) -> &'static str {
        match self {
            Self::Q8 => "Q8_0",
            Self::Q6 => "Q6_K",
            Self::Q5 => "Q5_K_M",
            Self::Bf16 => "BF16",
        }
    }

    pub(crate) fn of(selection: &Selection) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|quantization| *selection == quantization.selection())
    }

    pub(super) fn selection(self) -> Selection {
        selection(format!("ace-music-flash-acemusic-cpp-{}", self.name()))
    }

    /// Decoder and license texts belong to every quantization.
    pub(super) fn uses(self, model: &Asset) -> bool {
        let mut others = Self::ALL.into_iter().filter(|other| *other != self);
        others.all(|other| model.precision != other.name())
    }

    pub(super) fn weights(self, models_dir: &Path) -> Weights {
        let file = |part: &str| {
            models_dir
                .join(FOLDER)
                .join(format!("ACE-Music-V1-Flash-{part}.gguf"))
        };
        Weights {
            language: file(&format!("lm-{}", self.name())),
            dit: file(&format!("dit-{}", self.name())),
            decoder: file("decoder-F32"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_quantization_loads_exactly_its_own_pinned_files() {
        for quantization in Quantization::ALL {
            let models = super::super::models();
            let used: Vec<_> = models
                .iter()
                .filter(|model| quantization.uses(model))
                .map(|model| PathBuf::from(&model.file))
                .collect();
            let weights = quantization.weights(Path::new(""));
            for file in [&weights.language, &weights.dit, &weights.decoder] {
                assert!(used.contains(file), "{}", file.display());
            }
            let count = |ending| {
                used.iter()
                    .filter(|file| file.to_string_lossy().ends_with(ending))
                    .count()
            };
            assert_eq!(count(".gguf"), 3, "{used:?}");
            assert_eq!(
                used.len(),
                7,
                "weights, two licenses, notice and py3langid license"
            );
        }
    }

    #[test]
    fn all_files_come_from_one_fixed_revision_with_a_checksum() {
        for model in super::super::models() {
            let source = model.source.unwrap();
            assert_eq!(source.repository, "Serveurperso/ACE-Music-V1-Flash-GGUF");
            assert_eq!(source.revision, "ecafd84bdfeb3335ef97736c56b1cd21bada8000");
            assert!(model.file.starts_with(FOLDER));
            assert!(model.estimated_bytes > 0);
            let digits = model.sha256.strip_prefix("git:").map_or(64, |_| 44);
            assert_eq!(model.sha256.len(), digits, "{}", model.file);
        }
    }

    #[test]
    fn other_flash_models_have_no_quantization_here() {
        let mut selection = Quantization::Q8.selection();
        assert_eq!(Quantization::of(&selection), Some(Quantization::Q8));
        selection.synthesis = "ace-music-flash-bf16".into();
        assert_eq!(Quantization::of(&selection), None);
    }
}
