//! Music tokens of the recordings, kept so that no recording is heard twice.

use super::{
    events::{Code, Event, Failure, Phase},
    files,
    request::{Item, Request},
};
use crate::{
    audio::RATE,
    listen::{self, Listener},
};
use anyhow::{ensure, Context, Result};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};

const SHORTEST_SECONDS: usize = 1;
const LONGEST_SECONDS: usize = 600;

fn progress(phase: Phase, completed: usize, total: usize) {
    Event::Progress {
        phase,
        completed,
        total,
        loss: None,
    }
    .print();
}

fn failure(code: Code, item: usize) -> Failure {
    Failure {
        code,
        item: Some(item),
    }
}

/// Where the tokens of every recording are or will be. The name covers all that shapes them:
/// `tools`, the recording and the texts that help to hear it.
pub fn places(request: &Request, tools: &str) -> Result<Vec<PathBuf>> {
    let total = request.items.len();
    progress(Phase::Prepare, 0, total);
    let items = request.items.iter().enumerate();
    items
        .map(|(index, item)| {
            let audio = files::checksum(&item.audio)
                .with_context(|| failure(Code::AudioUnreadable, index))?;
            let identity = json!([tools, audio, item.caption, item.lyrics]).to_string();
            let name = format!("{:x}.json", Sha256::digest(identity));
            progress(Phase::Prepare, index + 1, total);
            Ok(request.work.join("cache").join(name))
        })
        .collect()
}

fn hear(listener: &Listener, item: &Item, index: usize) -> Result<Vec<u32>> {
    let recording =
        listen::read(&item.audio).with_context(|| failure(Code::AudioUnreadable, index))?;
    let samples = recording.0[0].len();
    ensure!(
        samples >= SHORTEST_SECONDS * RATE,
        failure(Code::AudioUnreadable, index)
    );
    ensure!(
        samples <= LONGEST_SECONDS * RATE,
        failure(Code::AudioTooLong, index)
    );
    listener.codes(recording, item.caption.trim(), item.lyrics.trim())
}

/// Hear the recordings whose tokens are missing. The models are only loaded if there are any.
pub fn fill(request: &Request, places: &[PathBuf]) -> Result<()> {
    let total = places.len();
    let missing: Vec<usize> = (0..total)
        .filter(|index| !places[*index].is_file())
        .collect();
    let mut done = total - missing.len();
    progress(Phase::Cache, done, total);
    if missing.is_empty() {
        return Ok(());
    }
    let listener = Listener::open(&request.base, &request.tokenizer)?;
    for index in missing {
        let codes = hear(&listener, &request.items[index], index)?;
        files::replace(&places[index], |file| {
            Ok(fs::write(file, serde_json::to_vec(&codes)?)?)
        })?;
        done += 1;
        progress(Phase::Cache, done, total);
    }
    Ok(())
}

pub fn load(place: &Path) -> Result<Vec<u32>> {
    Ok(serde_json::from_slice(&fs::read(place)?)?)
}
