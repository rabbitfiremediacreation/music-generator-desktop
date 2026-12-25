//! LoRA training for the models of ACE-Step 1.5.

mod adapter;
mod draw;
mod held_out;
mod lesson;
mod optimizer;
#[cfg(test)]
mod proof;
mod recordings;
mod trainer;

use crate::{
    base::{Base, Model, MODELS},
    model::{weights::PRECISION, Decoder},
};
use anyhow::{ensure, Context, Result};
use mlx_rs::memory as buffers;
use serde_json::json;
use std::{collections::BTreeMap, path::Path};
use trainer::Trainer;
use training_kit::{
    checkpoints::Checkpoints,
    events::{Code, Event, Failure, Phase},
    memory,
    request::Request,
    stop,
    stopwatch::Stopwatch,
};

/// Memory MLX may keep for reuse. Four times as much makes a step 5 % faster, but songs of many
/// lengths would fill it.
const CACHE_LIMIT: usize = 1 << 30;

fn ensure_accelerator() -> Result<()> {
    let mut available = false;
    // SAFETY: MLX only writes its answer to the given place.
    let status = unsafe { mlx_sys::mlx_metal_is_available(&mut available) };
    ensure!(
        status == 0 && available,
        Failure::from(Code::AcceleratorMissing)
    );
    Ok(())
}

/// Tell whether this computer can train, and with what.
pub fn probe() -> Result<()> {
    ensure_accelerator()?;
    let versions = BTreeMap::from([(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION").into())]);
    Event::Probe {
        base: MODELS[0].revision,
        device: "metal",
        versions,
    }
    .print();
    Ok(())
}

/// Train the adapter `path` asks for. Returns whether it was finished and not stopped.
pub fn train(path: &Path) -> Result<bool> {
    let request = std::fs::read(path).map_err(anyhow::Error::from);
    let request = request
        .and_then(|bytes| Request::parse(&bytes))
        .context(Failure::from(Code::InvalidRequest))?;
    ensure_accelerator()?;
    buffers::set_cache_limit(CACHE_LIMIT)?;
    let mut watch = Stopwatch::default();
    let model = Model::find(request.model.as_deref())?;
    let base = Base::find(&request.base, model)?;
    let keys = recordings::identify(&request, model)?;
    // Held out recordings do not shape the adapter, so they are not part of this.
    let trained = &keys[..request.items.len()];
    let identity = json!({"base": model.revision, "items": trained, "options": request.options});
    let checkpoints = Checkpoints::open(&request.work, &identity.to_string())?;
    watch.lap(Phase::Prepare);
    recordings::fill(&request, &base, &keys)?;
    buffers::clear_cache()?;
    watch.lap(Phase::Cache);

    stop::defer();
    let decoder = Decoder::open(&base.decoder, PRECISION)?;
    let mut recordings = recordings::load(&request, &keys, &decoder)?;
    let held_out = recordings.split_off(request.items.len());
    let mut trainer = Trainer::new(model, decoder, recordings, &held_out, request.options)?;
    trainer.restore(&checkpoints)?;
    if !trainer.run(&checkpoints)? {
        return Ok(false);
    }
    watch.lap(Phase::Train);
    let (weights, config) = checkpoints.publish(&request.output)?;
    Event::Result {
        weights,
        config,
        peak_memory_bytes: memory::peak()?,
        seconds: &watch.seconds,
    }
    .print();
    Ok(true)
}
