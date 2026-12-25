//! The texts of a song in the form `ace-train` turns into the prompts of the engine.
use crate::{audio::Recording, base, request::Item};
use serde::Serialize;
use sha2::{Digest, Sha256};

/// Raise it whenever the same song has to be prepared in another way.
const VERSION: u32 = 1;

/// Everything besides the audio that the model learns a song with.
#[derive(Serialize)]
pub struct Prompt<'a> {
    caption: String,
    lyrics: &'a str,
    language: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    bpm: Option<u32>,
    keyscale: &'a str,
    duration: u32,
}

impl<'a> Prompt<'a> {
    pub fn new(item: &'a Item, trigger: &str, recording: &Recording) -> Self {
        let caption = match trigger.trim() {
            "" => item.caption.clone(),
            trigger => format!("{trigger}, {}", item.caption),
        };
        Self {
            caption,
            lyrics: text(&item.lyrics, ""),
            language: text(&item.language, "unknown"),
            bpm: item.bpm,
            keyscale: text(&item.key, ""),
            duration: recording.seconds,
        }
    }

    /// Names the prepared song in the cache. A corrected text therefore only prepares its own song.
    pub fn key(&self, recording: &Recording) -> serde_json::Result<String> {
        let identity = (base::REVISION, VERSION, &recording.sha256, self);
        let digest = Sha256::digest(serde_json::to_vec(&identity)?);
        Ok(format!("{digest:x}"))
    }
}

fn text<'a>(value: &'a Option<String>, default: &'a str) -> &'a str {
    value
        .as_deref()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or(default)
}
