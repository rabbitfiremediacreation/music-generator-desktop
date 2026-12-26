//! Trains LoRAs for ACE-Step 1.5 SFT and XL-SFT on Apple silicon. The app speaks the protocol of
//! `docs/lora-training/README.md` with it.

mod base;
mod gguf;
mod model;
mod plugin;
mod prepare;
mod train;

use anyhow::{bail, Result};
use std::path::Path;
use training_kit::{
    conclude,
    events::{Code, Failure},
    stop,
};

/// Run a command. Returns whether it was finished and not stopped.
fn run(arguments: &[String]) -> Result<bool> {
    match arguments {
        [command] if command == "probe" => train::probe().map(|()| true),
        [command, request] if command == "train" => train::train(Path::new(request)),
        _ => bail!(Failure::from(Code::InvalidRequest)),
    }
}

/// Run one command line without the program name and return the exit code.
pub fn cli(arguments: impl Iterator<Item = String>) -> i32 {
    // The matrix units of newer chips shorten FP32 products, unless MLX is told otherwise
    // before its first one.
    std::env::set_var("MLX_ENABLE_TF32", "0");
    stop::listen();
    conclude(env!("CARGO_PKG_NAME"), run(&arguments.collect::<Vec<_>>()))
}
