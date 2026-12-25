//! The training request of the app, in the form every trainer of the app reads.

use crate::plan::INSTRUMENTAL;
use anyhow::{ensure, Result};
use serde::{Deserialize, Serialize};
use std::{ops::RangeInclusive, path::PathBuf};

const UNKNOWN: &str = "unknown";

fn instrumental() -> String {
    INSTRUMENTAL.into()
}

fn unknown() -> String {
    UNKNOWN.into()
}

/// One recording and what is known about it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub audio: PathBuf,
    pub caption: String,
    #[serde(default = "instrumental")]
    pub lyrics: String,
    #[serde(default = "unknown")]
    language: String,
    pub bpm: Option<u32>,
    pub key: Option<String>,
}

impl Item {
    pub fn language(&self) -> Option<&str> {
        Some(self.language.as_str()).filter(|language| *language != UNKNOWN)
    }
}

/// Rank and alpha stay within the limits of all adapter loaders of the app.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub rank: u32,
    pub alpha: u32,
    pub steps: u32,
    pub learning_rate: f32,
    pub batch_size: u32,
    pub seed: u32,
    pub checkpoint_every: u32,
}

#[derive(Debug, Deserialize)]
pub struct Request {
    /// Folder of the installed language model, 4-bit or 8-bit.
    pub base: PathBuf,
    /// Folder with the files that turn recordings into music tokens.
    pub tokenizer: PathBuf,
    pub items: Vec<Item>,
    #[serde(default)]
    pub trigger: Option<String>,
    pub work: PathBuf,
    pub output: PathBuf,
    pub options: Options,
}

impl Options {
    fn check(&self) -> Result<()> {
        const MANY: RangeInclusive<u32> = 1..=1_000_000;
        ensure!(
            (1..=512).contains(&self.rank)
                && (1..=4096).contains(&self.alpha)
                && (1..=64).contains(&self.batch_size)
                && MANY.contains(&self.steps)
                && MANY.contains(&self.checkpoint_every)
                && self.learning_rate > 0.0
                && self.learning_rate < 1.0,
            "An option is out of range"
        );
        Ok(())
    }
}

impl Request {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let request: Self = serde_json::from_slice(bytes)?;
        request.options.check()?;
        ensure!(!request.items.is_empty(), "There is nothing to train on");
        for item in &request.items {
            let texts = [&item.caption, &item.lyrics, &item.language];
            let texts = texts.into_iter().chain(&item.key);
            ensure!(
                texts.into_iter().all(|text| !text.trim().is_empty())
                    && item.bpm.is_none_or(|bpm| (1..=999).contains(&bpm)),
                "A recording is described wrongly"
            );
        }
        Ok(request)
    }

    pub fn trigger(&self) -> &str {
        self.trigger.as_deref().unwrap_or_default().trim()
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use serde_json::{json, Value};

    pub fn example() -> Value {
        json!({
            "base": "/lm", "tokenizer": "/tokenizer", "work": "/work", "output": "/output",
            "trigger": " zqblip ",
            "items": [{"audio": "/a.wav", "caption": "a calm melody", "bpm": 92, "key": "A minor"}],
            "options": {
                "rank": 16, "alpha": 16, "steps": 100, "learning_rate": 1e-4,
                "batch_size": 1, "seed": 42, "checkpoint_every": 50
            }
        })
    }

    fn parse(request: &Value) -> Result<Request> {
        Request::parse(request.to_string().as_bytes())
    }

    #[test]
    fn a_recording_without_lyrics_is_instrumental() {
        let request = parse(&example()).unwrap();
        assert_eq!(request.trigger(), "zqblip");
        let item = &request.items[0];
        assert_eq!(
            (item.lyrics.as_str(), item.language()),
            (INSTRUMENTAL, None)
        );
    }

    #[test]
    fn unusable_values_and_unknown_fields_are_refused() {
        for (place, value) in [
            ("/options/rank", json!(0)),
            ("/options/rank", json!(513)),
            ("/options/learning_rate", json!(1.0)),
            ("/options/steps", json!(1.5)),
            ("/items/0/caption", json!(" ")),
            ("/items/0/bpm", json!(1000)),
            ("/items", json!([])),
        ] {
            let mut request = example();
            *request.pointer_mut(place).unwrap() = value;
            assert!(parse(&request).is_err(), "{place}");
        }
        for place in ["/options", "/items/0"] {
            let mut request = example();
            request.pointer_mut(place).unwrap()["other"] = json!(1);
            assert!(parse(&request).is_err(), "{place}");
        }
    }
}
