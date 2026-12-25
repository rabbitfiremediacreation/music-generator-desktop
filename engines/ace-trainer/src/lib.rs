//! Trains LoRAs for ACE-Step 1.5 SFT. The app speaks the protocol of
//! `docs/lora-training/README.md` with this program, which leaves the work to `ace-train`.

mod accelerator;
mod adapter;
mod audio;
mod base;
mod cache;
mod checkpoints;
mod engine;
mod events;
mod failure;
mod files;
mod memory;
mod plan;
#[cfg(unix)]
mod plugin;
mod prompts;
mod request;
mod run;
mod stop;
mod training;

pub use engine::Engine;

use events::Event;
use failure::{Code, Ending, Failure, Result};
use std::{collections::BTreeMap, ffi::OsString, path::Path};
use stop::Stop;

/// The exit code after a stop. There is neither a result nor an error then.
const STOPPED: i32 = 143;

/// Run a command and return its exit code.
pub fn cli(engine: &Engine, arguments: impl Iterator<Item = OsString>) -> i32 {
    match dispatch(engine, &arguments.collect::<Vec<_>>()) {
        Ok(()) => 0,
        Err(Ending::Stopped) => STOPPED,
        Err(Ending::Failed(failure)) => {
            events::report(&Event::Error(failure));
            1
        }
    }
}

fn dispatch(engine: &Engine, arguments: &[OsString]) -> Result<()> {
    match arguments {
        [command] if command == "probe" => probe(engine),
        [command, request] if command == "train" => {
            let stop = Stop::listen()?;
            run::train(engine, &request::load(Path::new(request))?, &stop)
        }
        _ => Err(Failure::new(Code::InvalidRequest).into()),
    }
}

/// Check that `ace-train` starts and finds a graphics processor. This needs no weights.
fn probe(engine: &Engine) -> Result<()> {
    let device = accelerator::find()?;
    engine.check()?;
    events::report(&Event::Probe {
        base: base::REVISION,
        device,
        versions: BTreeMap::from([
            ("ace-trainer", env!("CARGO_PKG_VERSION").to_owned()),
            ("ace-train", engine::revision()),
        ]),
    });
    Ok(())
}
