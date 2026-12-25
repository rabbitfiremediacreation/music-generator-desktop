//! LoRA training for ACE-Step 1.5 SFT.
//!
//! `ace-step-mlx train <request.json>` follows the protocol of the app's other trainers, see
//! `docs/lora-training`.

mod adapter;
mod base;
mod checkpoints;
mod draw;
pub mod events;
mod files;
mod lesson;
mod memory;
mod optimizer;
#[cfg(test)]
mod proof;
mod recordings;
mod request;
pub mod stop;
mod stopwatch;
mod trainer;

pub use request::Item;

use crate::model::{weights::PRECISION, Decoder};
use anyhow::{ensure, Context, Result};
use base::Release;
use checkpoints::Checkpoints;
use events::{Code, Event, Failure, Phase};
use mlx_rs::memory as buffers;
use request::Request;
use serde_json::json;
use std::{collections::BTreeMap, path::Path};
use stopwatch::Stopwatch;
use trainer::Trainer;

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
    let release = Release::pinned();
    let versions = BTreeMap::from([(env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION").into())]);
    Event::Probe {
        base: &release.revision,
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
    let mut watch = Stopwatch::start();
    let release = Release::pinned();
    let keys = recordings::identify(&request, &release)?;
    let options = request.options;
    let identity = json!({"base": release.revision, "items": keys, "options": options});
    let config = adapter::config(&release, options.rank, options.alpha);
    let checkpoints = Checkpoints::open(&request.work, &identity.to_string(), config)?;
    watch.lap(Phase::Prepare);
    recordings::fill(&request, &keys)?;
    buffers::clear_cache()?;
    watch.lap(Phase::Cache);

    stop::defer();
    let decoder = Decoder::open(&request.base.join(base::MODEL), PRECISION)?;
    let recordings = recordings::load(&request, &keys, &decoder)?;
    let mut trainer = Trainer::new(decoder, recordings, options)?;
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
