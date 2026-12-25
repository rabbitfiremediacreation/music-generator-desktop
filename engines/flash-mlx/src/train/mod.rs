//! LoRA training for the language model on the quantized files the app already has.
//!
//! `flash-mlx train <request.json>` follows the protocol of the app's other trainers, see
//! `docs/lora-training`.

mod adapter;
mod draw;
mod graph;
mod optimizer;
#[cfg(test)]
mod proof;
mod recordings;
mod recurrence;
mod song;

use crate::{listen, model::language::LanguageModel, tokens::Text, CACHE_LIMIT};
use adapter::Layout;
use anyhow::{ensure, Context, Result};
use graph::Teacher;
use mlx_rs::{transforms::eval, Array};
use optimizer::Optimizer;
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use song::Song;
use std::path::{Path, PathBuf};
use training_kit::{
    checkpoints::Checkpoints,
    conclude,
    events::{Code, Event, Failure, Phase},
    files, memory,
    request::{Options, Request},
    stop,
    stopwatch::Stopwatch,
};

/// Files of the language model that shape a training.
const BASE: [&str; 2] = ["model.safetensors", "loop/weights.safetensors"];
/// Music tokens of one draw: 30 seconds.
const STRETCH: usize = 750;

/// What this trainer needs besides the common request.
#[derive(Deserialize)]
struct Extra {
    /// Folder with the files that turn recordings into music tokens.
    tokenizer: PathBuf,
}

/// Checksums of `names` in `folder` as one text. All of them have to be there.
fn identity(folder: &Path, names: &[&str]) -> Result<String> {
    let sums = names.iter().map(|name| files::checksum(&folder.join(name)));
    let sums = sums
        .collect::<Result<Vec<_>>>()
        .context(Failure::from(Code::BaseMissing))?;
    Ok(sums.join(" "))
}

/// Everything a step changes.
struct Trainer {
    teacher: Teacher,
    tensors: Vec<Array>,
    optimizer: Optimizer,
    options: Options,
}

impl Trainer {
    fn new(base: &Path, text: &Text, options: Options) -> Result<Self> {
        let mut model = LanguageModel::open(base, None)?;
        let projections = model.exchangeable();
        ensure!(!projections.is_empty(), "The base model is not quantized");
        let (layout, tensors) = Layout::start(
            projections,
            options.rank as i32,
            options.alpha as i32,
            options.seed.into(),
        )?;
        Ok(Self {
            teacher: Teacher::new(model, text, layout)?,
            optimizer: Optimizer::new(&tensors, options.learning_rate, options.steps)?,
            tensors,
            options,
        })
    }

    /// Learn from one batch and return its loss. Every step depends only on the seed, its
    /// number and the state, so a continued training repeats it.
    fn step(&mut self, songs: &[Song]) -> Result<f32> {
        let (batch, seed) = (self.options.batch_size, self.options.seed);
        let share = Array::from_f32(1.0 / batch as f32);
        let mut total = 0.0;
        let mut sums: Option<Vec<Array>> = None;
        for index in 0..batch {
            let number = u64::from(self.optimizer.taken) * u64::from(batch) + u64::from(index);
            let song = &songs[draw::song(number, songs.len(), seed)];
            let start = draw::start(number, song.len(), STRETCH, seed);
            let stretch = song.stretch(start, STRETCH);
            let (loss, gradients) = self.teacher.gradients(&stretch, &self.tensors)?;
            let gradients = gradients.iter().map(|gradient| gradient * &share);
            let gradients: Vec<Array> = match sums.take() {
                Some(sums) => sums.iter().zip(gradients).map(|(a, b)| a + b).collect(),
                None => gradients.collect(),
            };
            eval(gradients.iter().chain([&loss]))?;
            total += loss.item_exact::<f32>() / batch as f32;
            sums = Some(gradients);
        }
        ensure!(total.is_finite(), Failure::from(Code::TrainingDiverged));
        let gradients = sums.context("A batch has no songs")?;
        self.optimizer.step(&mut self.tensors, &gradients)?;
        Ok(total)
    }

    /// Go on from the newest saved step, if there is one.
    fn restore(&mut self, checkpoints: &Checkpoints) -> Result<()> {
        if let Some(newest) = checkpoints.latest() {
            self.tensors = self.teacher.layout().load(&newest.weights)?;
            self.optimizer.restore(&newest.optimizer, newest.step)?;
        }
        Ok(())
    }

    fn save(&self, checkpoints: &Checkpoints) -> Result<()> {
        let layout = self.teacher.layout();
        let weights = |file: &Path| {
            let named = layout.named(&self.tensors);
            Ok(Array::save_safetensors(named, None, file)?)
        };
        checkpoints.save(self.optimizer.taken, &layout.config(), weights, |file| {
            self.optimizer.save(file)
        })
    }

    /// Train up to the last step, saving regularly and before a stop. Returns whether it got
    /// there.
    fn run(&mut self, songs: &[Song], checkpoints: &Checkpoints) -> Result<bool> {
        let steps = self.options.steps;
        let progress = |completed: u32, loss| {
            Event::progress(Phase::Train, completed as usize, steps as usize, loss);
        };
        progress(self.optimizer.taken, None);
        while self.optimizer.taken < steps {
            if stop::requested() {
                return Ok(false);
            }
            let loss = self.step(songs)?;
            let taken = self.optimizer.taken;
            progress(taken, Some(loss));
            let regular = taken.is_multiple_of(self.options.checkpoint_every) || taken == steps;
            if regular || stop::requested() {
                self.save(checkpoints)?;
            }
        }
        Ok(true)
    }
}

/// Songs as token sequences.
fn songs(request: &Request, tokenizer: &Path, text: &Text, tools: &str) -> Result<Vec<Song>> {
    let places = recordings::places(request, tools)?;
    recordings::fill(request, tokenizer, &places)?;
    let items = request.items.iter().zip(&places);
    items
        .map(|(item, place)| Song::new(text, item, request.trigger(), &recordings::load(place)?))
        .collect()
}

/// Returns whether the training was finished and not stopped.
fn train(path: &Path) -> Result<bool> {
    let request = std::fs::read(path).map_err(anyhow::Error::from);
    let (request, Extra { tokenizer }) = request
        .and_then(|bytes| Ok((Request::parse(&bytes)?, serde_json::from_slice(&bytes)?)))
        .context(Failure::from(Code::InvalidRequest))?;
    mlx_rs::memory::set_cache_limit(CACHE_LIMIT)?;
    let mut watch = Stopwatch::default();
    let base = identity(&request.base, &BASE)?;
    let tools = identity(&tokenizer, &listen::FILES)?;
    watch.lap(Phase::Prepare);
    let text = Text::open(&request.base)?;
    let songs = songs(&request, &tokenizer, &text, &format!("{base} {tools}"))?;
    let mut identity = Sha256::new();
    songs.iter().for_each(|song| song.identify(&mut identity));
    let songs_identity = format!("{:x}", identity.finalize());
    let identity = json!({"base": base, "songs": songs_identity, "options": request.options});
    let checkpoints = Checkpoints::open(&request.work, &identity.to_string())?;
    mlx_rs::memory::clear_cache()?;
    watch.lap(Phase::Cache);

    stop::defer();
    let mut trainer = Trainer::new(&request.base, &text, request.options)?;
    trainer.restore(&checkpoints)?;
    if !trainer.run(&songs, &checkpoints)? {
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

/// Run `train <request.json>` and return the exit code. A stop is neither result nor error.
pub fn main(mut arguments: impl Iterator<Item = String>) -> i32 {
    // The matrix units of newer chips shorten FP32 products, unless MLX is told otherwise
    // before its first one.
    std::env::set_var("MLX_ENABLE_TF32", "0");
    stop::listen();
    let ending = match (arguments.next(), arguments.next()) {
        (Some(request), None) => train(Path::new(&request)),
        _ => Err(Failure::from(Code::InvalidRequest).into()),
    };
    conclude("flash-mlx", ending)
}
