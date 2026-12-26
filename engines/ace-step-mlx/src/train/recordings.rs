//! Prepared recordings, kept so that none is encoded twice.

use super::draw::Recording;
use crate::{
    base::{Base, Model},
    model::Decoder,
    prepare::{Conditioner, Prepared},
};
use anyhow::Result;
use serde_json::json;
use std::path::PathBuf;
use training_kit::{recordings, request::Request};

/// Changes whenever the preparation gives different numbers.
const VERSION: u32 = 2;

/// A key of everything that shapes each prepared recording, the held out ones last.
pub fn identify(request: &Request, model: &Model) -> Result<Vec<String>> {
    recordings::identify(&request.recordings(), |item, audio| {
        let texts = json!([item.caption, item.lyrics, item.language, item.bpm, item.key]);
        json!([VERSION, model.revision, audio, texts, request.trigger()])
    })
}

fn places(request: &Request, keys: &[String]) -> Vec<PathBuf> {
    let cache = request.work.join("cache");
    let names = keys.iter().map(|key| format!("{key}.safetensors"));
    names.map(|name| cache.join(name)).collect()
}

/// Prepare the recordings that are missing.
pub fn fill(request: &Request, base: &Base, keys: &[String]) -> Result<()> {
    let items = request.recordings();
    recordings::fill(
        &places(request, keys),
        || Conditioner::open(base),
        |conditioner, index, file| {
            let item = items[index];
            let recording = recordings::read(item, index)?;
            let prepared = conditioner.prepare(&recording, item, request.trigger())?;
            prepared.save(file)
        },
    )
}

/// Read all prepared recordings in the form the decoder trains with, in the same order.
pub fn load(request: &Request, keys: &[String], decoder: &Decoder) -> Result<Vec<Recording>> {
    let places = places(request, keys);
    let recordings = places.iter().map(|place| {
        let Prepared { latents, texts } = Prepared::load(place)?;
        Recording::new(decoder, latents, &texts)
    });
    recordings.collect()
}
