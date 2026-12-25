//! What a dataset consists of, as the interface and the trainers see it.
use super::{
    origin::Origin,
    readiness::{self, Issue},
};
use serde::{Deserialize, Serialize};

/// Why the user may train with a recording. The app never chooses this itself.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum UsageRight {
    Own,
    Permission,
    PublicDomain,
}

/// Whether a recording trains the adapter or stays unheard for the listening test.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Split {
    Train,
    HeldOut,
}

#[derive(Debug, Serialize)]
pub struct Dataset {
    pub id: String,
    pub name: String,
    pub trigger_word: String,
    pub recordings: Vec<Recording>,
    pub issues: Vec<Issue>,
    /// Whether neither the dataset nor any of its recordings and clips has an issue.
    pub ready: bool,
}

/// An empty language or key and a tempo of 0 mean that it is unknown.
#[derive(Debug, Serialize)]
pub struct Recording {
    pub id: String,
    pub name: String,
    pub seconds: f64,
    pub usage_right: Option<UsageRight>,
    pub split: Split,
    pub language: String,
    pub bpm: u32,
    pub key: String,
    /// Where a song of the library came from. Nothing is known about files.
    pub origin: Option<Origin>,
    /// The only provider whose models may train with this recording, if a license limits it.
    pub trains_only: Option<&'static str>,
    pub clips: Vec<Clip>,
    pub issues: Vec<Issue>,
}

/// A section of a recording, in seconds from its beginning.
#[derive(Clone, Debug, Serialize)]
pub struct Clip {
    pub id: String,
    pub start: f64,
    pub end: f64,
    pub caption: String,
    pub lyrics: String,
    pub issues: Vec<Issue>,
}

/// One line in the list of datasets.
#[derive(Debug, Serialize)]
pub struct Summary {
    pub id: String,
    pub name: String,
    pub recordings: usize,
    pub seconds: f64,
    pub ready: bool,
}

impl Dataset {
    pub(super) fn new(
        id: String,
        name: String,
        trigger_word: String,
        recordings: Vec<Recording>,
    ) -> Self {
        let issues = readiness::dataset(&recordings);
        let ready = issues.is_empty() && recordings.iter().all(Recording::ready);
        Self {
            id,
            name,
            trigger_word,
            recordings,
            issues,
            ready,
        }
    }

    pub(super) fn summary(self) -> Summary {
        Summary {
            recordings: self.recordings.len(),
            seconds: self.recordings.iter().map(|item| item.seconds).sum(),
            id: self.id,
            name: self.name,
            ready: self.ready,
        }
    }
}

impl Recording {
    fn ready(&self) -> bool {
        self.issues.is_empty() && self.clips.iter().all(|clip| clip.issues.is_empty())
    }
}

/// Changes to a dataset. Missing fields stay as they are.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DatasetChange {
    pub name: Option<String>,
    pub trigger_word: Option<String>,
}

/// Changes to a recording. Missing fields stay as they are.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct RecordingChange {
    pub name: Option<String>,
    pub usage_right: Option<UsageRight>,
    pub split: Option<Split>,
    pub language: Option<String>,
    pub bpm: Option<u32>,
    pub key: Option<String>,
}

/// Changes to a clip. Missing fields stay as they are.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ClipChange {
    pub start: Option<f64>,
    pub end: Option<f64>,
    pub caption: Option<String>,
    pub lyrics: Option<String>,
}
