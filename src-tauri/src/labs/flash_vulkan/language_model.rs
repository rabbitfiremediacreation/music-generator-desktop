use super::super::selection;
use crate::catalog::Selection;
use serde::{Deserialize, Serialize};

/// The official language models the engine reads, named like their folders. DiT and decoder are the same for all.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub enum LanguageModel {
    #[serde(rename = "lm")]
    Bf16,
    #[serde(rename = "lm-int8")]
    Int8,
    #[serde(rename = "lm-int4")]
    Int4,
}

impl LanguageModel {
    pub(super) const ALL: [Self; 3] = [Self::Bf16, Self::Int8, Self::Int4];

    /// Folder of the model and value of the engine's option.
    pub fn name(self) -> &'static str {
        match self {
            Self::Bf16 => "lm",
            Self::Int8 => "lm-int8",
            Self::Int4 => "lm-int4",
        }
    }

    /// Ends the model IDs. Songs from before there was a choice carry the one with `bf16`.
    fn precision(self) -> &'static str {
        match self {
            Self::Bf16 => "bf16",
            Self::Int8 => "int8",
            Self::Int4 => "int4",
        }
    }

    pub(crate) fn of(selection: &Selection) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|language_model| *selection == language_model.selection())
    }

    pub(super) fn selection(self) -> Selection {
        selection(format!("ace-music-flash-vulkan-{}", self.precision()))
    }

    /// The official profile with the same weights, which the one of this engine takes its files and terms from.
    pub(super) fn official(self) -> Selection {
        selection(format!("ace-music-flash-{}", self.precision()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::catalog;

    const FOLDER: &str = "ace-music-flash/24af681c6be5";

    #[test]
    fn songs_from_before_the_choice_still_name_the_bf16_model() {
        let saved = serde_json::json!({"provider": "ace-music-flash",
            "synthesis": "ace-music-flash-vulkan-bf16", "language": ""});
        let saved = serde_json::from_value(saved).unwrap();
        assert_eq!(LanguageModel::of(&saved), Some(LanguageModel::Bf16));
        for language_model in LanguageModel::ALL {
            let selection = language_model.selection();
            assert_eq!(LanguageModel::of(&selection), Some(language_model));
            assert_eq!(LanguageModel::of(&language_model.official()), None);
        }
    }

    #[test]
    fn every_language_model_brings_its_own_folder_and_the_shared_audio_models() {
        let catalog = catalog();
        for language_model in LanguageModel::ALL {
            let files = catalog
                .profile(&language_model.official())
                .unwrap()
                .files
                .clone();
            let needed = |file: &str| files.contains(&format!("{FOLDER}/{file}"));
            for file in [
                "config.json",
                "model.safetensors",
                "tokenizer.json",
                "loop/config.json",
                "loop/weights.safetensors",
            ] {
                let file = format!("{}/{file}", language_model.name());
                assert!(needed(&file), "{file}");
            }
            for file in [
                "dit/config.json",
                "dit/weights.safetensors",
                "dit/tokenizer/tokenizer.json",
                "decoder/config.json",
                "decoder/weights.safetensors",
                "LICENSE",
            ] {
                assert!(needed(file), "{file}");
            }
            for other in LanguageModel::ALL {
                let folder = format!("{FOLDER}/{}/", other.name());
                let used = files.iter().any(|file| file.starts_with(&folder));
                assert_eq!(used, other == language_model, "{folder}");
            }
        }
    }
}
