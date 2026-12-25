//! Trains LoRAs for ACE-Step 1.5 SFT on Apple silicon, without Python.

mod model;
mod prepare;
mod train;

use anyhow::{bail, Result};
use std::path::Path;
use train::{
    events::{self, Code, Failure},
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

/// A stop is neither a result nor an error.
fn main() {
    // The matrix units of newer chips shorten FP32 products, unless MLX is told otherwise
    // before its first one.
    std::env::set_var("MLX_ENABLE_TF32", "0");
    stop::listen();
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let code = match run(&arguments) {
        Ok(true) => 0,
        Ok(false) => stop::EXIT_CODE,
        Err(error) => {
            eprintln!("ace-step-mlx: {error:#}");
            events::report(&error);
            1
        }
    };
    std::process::exit(code);
}
