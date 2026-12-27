//! What the trainers written with MLX have in common: the protocol of
//! `docs/lora-training/README.md` and the files of a training. How a model learns is not in here.

pub mod checkpoints;
pub mod events;
pub mod files;
#[cfg(target_os = "macos")]
pub mod memory;
pub mod recordings;
pub mod request;
pub mod stop;
pub mod stopwatch;
pub mod wav;

/// Report how a command ended and return the exit code of its process. `Ok(false)` is a stop,
/// which is neither a result nor an error.
pub fn conclude(program: &str, ending: anyhow::Result<bool>) -> i32 {
    match ending {
        Ok(true) => 0,
        Ok(false) => stop::EXIT_CODE,
        Err(error) => {
            eprintln!("{program}: {error:#}");
            events::report(&error);
            1
        }
    }
}
