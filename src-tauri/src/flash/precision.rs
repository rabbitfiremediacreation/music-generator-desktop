//! How precisely the app's own engine computes the diffusion transformer of a song.
use super::FlashOptions;
use crate::{catalog::Selection, db::Database, error::Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::OnceLock;

/// Key of a stored song's parameters. Songs without it were made with the default.
pub(crate) const KEY: &str = "dit_precision";

/// Named as the engine takes and reports them.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub enum DitPrecision {
    /// The published weights.
    #[default]
    #[serde(rename = "BF16")]
    Bf16,
    #[serde(rename = "8-bit")]
    Bits8,
    #[serde(rename = "4-bit")]
    Bits4,
}

impl DitPrecision {
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Bf16 => "BF16",
            Self::Bits8 => "8-bit",
            Self::Bits4 => "4-bit",
        }
    }

    /// The setting on this computer before the user chooses one. Settings are read often, so it is
    /// worked out once.
    pub(crate) fn preset() -> Self {
        static PRESET: OnceLock<DitPrecision> = OnceLock::new();
        *PRESET.get_or_init(|| Self::preset_for(crate::hardware::ram_bytes()))
    }

    /// 8-bit where memory is short: it needs over a gigabyte less and hardly changes the sound.
    fn preset_for(ram_bytes: u64) -> Self {
        let short = crate::catalog::catalog()
            .profiles
            .iter()
            .filter_map(|profile| profile.engine_settings.as_ref())
            .any(|settings| settings.short_of_memory(ram_bytes));
        if short {
            Self::Bits8
        } else {
            Self::default()
        }
    }

    /// The precision a stored song is made with.
    pub(super) fn saved(params: &Value) -> Result<Self> {
        let saved = Option::<Self>::deserialize(&params[KEY])?;
        Ok(saved.unwrap_or_default())
    }

    /// The precision for a new song: that of the song it goes on from, otherwise the one from the
    /// settings. Nothing for engines that do not offer the choice.
    pub(crate) fn for_new_song(
        db: &Database,
        selection: &Selection,
        options: Option<&FlashOptions>,
    ) -> Result<Option<Self>> {
        let catalog = crate::catalog::catalog();
        let offered = catalog
            .profile(selection)
            .is_some_and(|profile| profile.engine_settings.is_some());
        if !offered {
            return Ok(None);
        }
        let retake = options.and_then(|options| options.retake.as_ref());
        Ok(Some(match retake {
            Some(retake) => Self::saved(&db.song(&retake.song_id)?.params)?,
            None => db.settings()?.flash_dit_precision,
        }))
    }
}

#[cfg(test)]
mod tests;
