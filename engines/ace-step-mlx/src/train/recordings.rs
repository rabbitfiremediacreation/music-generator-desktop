//! Prepared recordings, kept so that none is encoded twice.

use super::{
    base::{Release, ENCODER, MODEL, READER, SILENCE, TOKENIZER},
    draw::Recording,
    events::{Code, Event, Failure, Phase},
    files,
    request::{Item, Request},
};
use crate::{
    model::Decoder,
    prepare::{self, Conditioner, Files, Prepared, Silence, Stereo, RATE},
};
use anyhow::{ensure, Context, Result};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Changes whenever the preparation gives different numbers.
const VERSION: u32 = 1;
const SHORTEST_SECONDS: usize = 1;
const LONGEST_SECONDS: usize = 600;

fn failure(code: Code, item: usize) -> Failure {
    Failure {
        code,
        item: Some(item),
    }
}

/// Check the base and return a key of everything that shapes each prepared recording.
pub fn identify(request: &Request, release: &Release) -> Result<Vec<String>> {
    let total = request.items.len();
    let progress = |completed| Event::progress(Phase::Prepare, completed, total, None);
    progress(0);
    release.verify(&request.base)?;
    let items = request.items.iter().enumerate();
    items
        .map(|(index, item)| {
            let audio = files::checksum(&item.audio)
                .with_context(|| failure(Code::AudioUnreadable, index))?;
            let texts = json!([item.caption, item.lyrics, item.language, item.bpm, item.key]);
            let identity = json!([VERSION, release.revision, audio, texts, request.trigger()]);
            progress(index + 1);
            Ok(format!("{:x}", Sha256::digest(identity.to_string())))
        })
        .collect()
}

fn place(request: &Request, key: &str) -> PathBuf {
    request
        .work
        .join("cache")
        .join(format!("{key}.safetensors"))
}

fn read(item: &Item, index: usize) -> Result<Stereo> {
    let unreadable = failure(Code::AudioUnreadable, index);
    let recording = prepare::read(&item.audio).context(unreadable)?;
    ensure!(recording.frames() >= SHORTEST_SECONDS * RATE, unreadable);
    ensure!(
        recording.frames() <= LONGEST_SECONDS * RATE,
        failure(Code::AudioTooLong, index)
    );
    Ok(recording)
}

pub fn open(base: &Path) -> Result<Conditioner> {
    Conditioner::open(&Files {
        encoder: &base.join(ENCODER),
        reader: &base.join(READER),
        tokenizer: &base.join(TOKENIZER),
        model: &base.join(MODEL),
        silence: &Silence::open(&base.join(SILENCE))?,
    })
}

/// Prepare the recordings that are missing. The models are only loaded if there are any.
pub fn fill(request: &Request, keys: &[String]) -> Result<()> {
    let places: Vec<PathBuf> = keys.iter().map(|key| place(request, key)).collect();
    let missing = (0..places.len()).filter(|index| !places[*index].is_file());
    let missing: Vec<usize> = missing.collect();
    let mut done = places.len() - missing.len();
    let progress = |completed| Event::progress(Phase::Cache, completed, places.len(), None);
    progress(done);
    if missing.is_empty() {
        return Ok(());
    }
    let conditioner = open(&request.base)?;
    for index in missing {
        let item = &request.items[index];
        let recording = read(item, index)?;
        let prepared = conditioner.prepare(&recording, item, request.trigger())?;
        files::replace(&places[index], |file| prepared.save(file))?;
        done += 1;
        progress(done);
    }
    Ok(())
}

/// Read all prepared recordings in the form the decoder trains with.
pub fn load(request: &Request, keys: &[String], decoder: &Decoder) -> Result<Vec<Recording>> {
    let silence = Silence::open(&request.base.join(SILENCE))?;
    let keys = keys.iter();
    keys.map(|key| {
        let Prepared { latents, texts } = Prepared::load(&place(request, key))?;
        let silence = silence.frames(latents.dim(1))?;
        Recording::new(decoder, latents, &texts, &silence)
    })
    .collect()
}
