//! The publisher's service prints where it loads its models from, whatever its log level is.
use crate::{engine::process::OwnedProcess, error::Result};
use std::{
    fs::OpenOptions,
    io::{BufRead, BufReader, Read, Write},
    path::Path,
};

const MODELS: &str = "<models>";

/// Write what the service prints to `log`, with the folder of its models left out.
/// Its error output must be piped.
pub(super) fn follow(process: &mut OwnedProcess, log: &Path, models: &Path) -> Result<()> {
    let Some(output) = process.take_stderr() else {
        return Ok(());
    };
    let log = OpenOptions::new().create(true).append(true).open(log)?;
    let models = models.to_string_lossy().into_owned();
    std::thread::spawn(move || copy(output, log, &models));
    Ok(())
}

/// Reads to the end even if the log cannot be written: the service fails on a closed pipe.
fn copy(output: impl Read, mut log: impl Write, models: &str) {
    let mut output = BufReader::new(output);
    let mut line = Vec::new();
    while output
        .read_until(b'\n', &mut line)
        .is_ok_and(|read| read > 0)
    {
        let text = String::from_utf8_lossy(&line).replace(models, MODELS);
        let _ = log.write_all(text.as_bytes());
        line.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOLDER: &str = "/Users/someone/Models/ace-music-flash/24af681c6be5";

    fn logged(output: &[u8]) -> String {
        let mut log = Vec::new();
        copy(output, &mut log, FOLDER);
        String::from_utf8(log).unwrap()
    }

    #[test]
    fn the_model_folder_is_left_out_and_every_message_stays() {
        let output = format!(
            "Loading DiT [mlx] — {FOLDER}/dit\n\
             Failed to load DiT [mlx] in 0.10 s: {FOLDER}/dit/model.safetensors is damaged\n\
             Dispatch: no space left"
        );
        assert_eq!(
            logged(output.as_bytes()),
            "Loading DiT [mlx] — <models>/dit\n\
             Failed to load DiT [mlx] in 0.10 s: <models>/dit/model.safetensors is damaged\n\
             Dispatch: no space left"
        );
    }

    #[test]
    fn output_that_is_no_text_does_not_end_the_log() {
        assert_eq!(
            logged(b"\xff\nError: stopped\n"),
            "\u{fffd}\nError: stopped\n"
        );
    }

    #[test]
    fn the_output_is_read_to_its_end_when_the_log_is_full() {
        let mut output = std::io::Cursor::new(b"one\ntwo\n");
        copy(&mut output, &mut [0u8; 1][..], FOLDER);
        assert_eq!(output.position(), 8);
    }
}
