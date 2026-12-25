//! Music tokens of the recordings, kept so that no recording is heard twice.

use crate::listen::Listener;
use anyhow::Result;
use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
};
use training_kit::{recordings, request::Request};

/// Where the tokens of every recording are or will be. The name covers all that shapes them:
/// `tools`, the recording and the texts that help to hear it.
pub fn places(request: &Request, tools: &str) -> Result<Vec<PathBuf>> {
    let items: Vec<_> = request.items.iter().collect();
    let names = recordings::identify(&items, |item, audio| {
        json!([tools, audio, item.caption, item.lyrics])
    })?;
    let cache = request.work.join("cache");
    let places = names.iter().map(|name| cache.join(format!("{name}.json")));
    Ok(places.collect())
}

/// Hear the recordings whose tokens are missing.
pub fn fill(request: &Request, tokenizer: &Path, places: &[PathBuf]) -> Result<()> {
    recordings::fill(
        places,
        || Listener::open(&request.base, tokenizer),
        |listener, index, file| {
            let item = &request.items[index];
            let recording = recordings::read(item, index)?;
            let codes = listener.codes(recording, item.caption.trim(), item.lyrics.trim())?;
            Ok(fs::write(file, serde_json::to_vec(&codes)?)?)
        },
    )
}

pub fn load(place: &Path) -> Result<Vec<u32>> {
    Ok(serde_json::from_slice(&fs::read(place)?)?)
}
