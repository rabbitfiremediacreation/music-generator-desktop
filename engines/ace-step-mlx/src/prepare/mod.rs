//! Turns a recording and its description into what the decoder sees when the app makes music.

mod encoder;
mod prompt;
mod reader;
mod silence;
mod transformer;
mod wav;

pub use silence::Silence;
pub use wav::{read, Stereo, RATE};

use crate::train::Item;
use anyhow::{Context, Result};
use encoder::Encoder;
use mlx_rs::{transforms::eval, Array};
use reader::Reader;
use std::{collections::HashMap, path::Path};

/// Names of the Python trainer's cache.
const LATENTS: &str = "target_latents";
const TEXTS: &str = "encoder_hidden_states";

/// Where the parts of the published model lie.
pub struct Files<'a> {
    pub encoder: &'a Path,
    pub reader: &'a Path,
    pub tokenizer: &'a Path,
    pub model: &'a Path,
    pub silence: &'a Silence,
}

/// One prepared recording.
pub struct Prepared {
    /// `[1, frames, 64]` in FP32.
    pub latents: Array,
    /// `[1, tokens, 2048]`: lyrics, timbre and description.
    pub texts: Array,
}

impl Prepared {
    pub fn save(&self, file: &Path) -> Result<()> {
        let tensors = [(LATENTS, &self.latents), (TEXTS, &self.texts)];
        Ok(Array::save_safetensors(tensors, None, file)?)
    }

    pub fn load(file: &Path) -> Result<Self> {
        let mut tensors: HashMap<_, _> = Array::load_safetensors(file)?;
        let mut take = |name: &str| {
            let tensor = tensors.remove(name);
            tensor.with_context(|| format!("The prepared recording lacks {name}"))
        };
        Ok(Self {
            latents: take(LATENTS)?,
            texts: take(TEXTS)?,
        })
    }
}

pub struct Conditioner {
    encoder: Encoder,
    reader: Reader,
}

impl Conditioner {
    pub fn open(files: &Files) -> Result<Self> {
        Ok(Self {
            encoder: Encoder::open(files.encoder)?,
            reader: Reader::open(files)?,
        })
    }

    pub fn prepare(&self, recording: &Stereo, item: &Item, trigger: &str) -> Result<Prepared> {
        let seconds = recording.frames() / RATE;
        let prepared = Prepared {
            latents: self.encoder.encode(recording)?,
            texts: self.reader.read(
                &prompt::description(item, trigger, seconds),
                &prompt::lyrics(item),
            )?,
        };
        eval([&prepared.latents, &prepared.texts])?;
        Ok(prepared)
    }
}
