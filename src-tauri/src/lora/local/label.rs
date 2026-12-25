//! What an adapter is kept with, beyond what its files say.
use serde::{Deserialize, Serialize};

/// An adapter that was trained on this computer.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub(crate) struct Trained {
    pub trainer: String,
    pub step: u32,
    pub rank: u32,
    pub alpha: u32,
    /// A hint for descriptions. The adapter also works without it.
    pub trigger: String,
    /// Only a listening comparison uses the adapter, so it is not offered for songs.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub candidate: bool,
}

/// Nothing of this is known about a file the user chose.
#[derive(Default)]
pub(crate) struct Label {
    /// Replaces the name of the file.
    pub name: Option<String>,
    /// The family of the model that the adapter has to belong to.
    pub family: Option<&'static str>,
    pub trained: Option<Trained>,
}
