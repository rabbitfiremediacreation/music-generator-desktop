//! The training request of the app, checked before anything is started.
use crate::failure::{Code, Failure};
use serde::{Deserialize, Serialize};
use std::{
    ops::RangeInclusive,
    path::{Path, PathBuf},
};

/// The limits of `ace-train`.
const RANK: RangeInclusive<u32> = 1..=256;
const ALPHA: RangeInclusive<u32> = 1..=1024;
const BATCH_SIZE: RangeInclusive<u32> = 1..=64;
const STEPS: RangeInclusive<u32> = 1..=1_000_000;
const BPM: RangeInclusive<u32> = 1..=999;

#[derive(Deserialize)]
pub struct Request {
    /// The folder with the weights.
    pub base: PathBuf,
    pub items: Vec<Item>,
    #[serde(default)]
    pub trigger: String,
    pub work: PathBuf,
    pub output: PathBuf,
    pub options: Options,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub audio: PathBuf,
    pub caption: String,
    pub lyrics: Option<String>,
    pub language: Option<String>,
    pub bpm: Option<u32>,
    pub key: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub rank: u32,
    pub alpha: u32,
    pub steps: u32,
    pub learning_rate: f64,
    pub batch_size: u32,
    pub seed: u32,
    pub checkpoint_every: u32,
}

impl Request {
    fn valid(&self) -> bool {
        let absolute = [&self.base, &self.work, &self.output];
        absolute.iter().all(|folder| folder.is_absolute())
            && !self.items.is_empty()
            && self.items.iter().all(Item::valid)
            && self.options.valid()
    }
}

impl Item {
    fn valid(&self) -> bool {
        self.audio.to_str().is_some()
            && !self.caption.trim().is_empty()
            && self.bpm.is_none_or(|bpm| BPM.contains(&bpm))
    }
}

impl Options {
    fn valid(&self) -> bool {
        RANK.contains(&self.rank)
            && ALPHA.contains(&self.alpha)
            && STEPS.contains(&self.steps)
            && self.learning_rate > 0.0
            && self.learning_rate < 1.0
            && BATCH_SIZE.contains(&self.batch_size)
            && self.checkpoint_every > 0
    }
}

pub fn load(path: &Path) -> Result<Request, Failure> {
    let content = std::fs::read(path).ok();
    content
        .and_then(|content| parse(&content))
        .ok_or(Failure::new(Code::InvalidRequest))
}

fn parse(content: &[u8]) -> Option<Request> {
    let request = serde_json::from_slice::<Request>(content);
    request
        .inspect_err(|error| eprintln!("[ace-trainer] Request: {error}"))
        .ok()
        .filter(Request::valid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn request(change: impl Fn(&mut Value)) -> Option<Request> {
        let mut request = json!({
            "base": "/base", "work": "/work", "output": "/output",
            "items": [{"audio": "/a.wav", "caption": "calm piano"}],
            "options": {"rank": 32, "alpha": 64, "steps": 100, "learning_rate": 1e-4,
                "batch_size": 1, "seed": 4_294_967_295_u32, "checkpoint_every": 50},
        });
        change(&mut request);
        parse(&serde_json::to_vec(&request).unwrap())
    }

    #[test]
    fn a_minimal_request_is_complete() {
        assert_eq!(request(|_| {}).unwrap().trigger, "");
    }

    #[test]
    fn everything_outside_the_limits_is_refused() {
        let changes: [fn(&mut Value); 11] = [
            |request| request["items"] = json!([]),
            |request| request["items"][0]["caption"] = json!(" "),
            |request| request["items"][0]["bpm"] = json!(1000),
            |request| request["items"][0]["genre"] = json!("jazz"),
            |request| request["work"] = json!("relative"),
            |request| request["options"]["rank"] = json!(257),
            |request| request["options"]["alpha"] = json!(1025),
            |request| request["options"]["batch_size"] = json!(65),
            |request| request["options"]["learning_rate"] = json!(0),
            |request| request["options"]["checkpoint_every"] = json!(0),
            |request| request["options"]["dropout"] = json!(0.1),
        ];
        for (index, change) in changes.into_iter().enumerate() {
            assert!(request(change).is_none(), "change {index}");
        }
    }
}
