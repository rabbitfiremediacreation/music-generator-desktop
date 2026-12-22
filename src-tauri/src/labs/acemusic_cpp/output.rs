//! What the engine prints. Some messages name files or repeat parts of the lyrics, so only known ones are kept.
use super::{super::privacy::without_paths, stages::Stages};
use std::{
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, Read, Write},
    path::Path,
};

/// Messages about models, stages and the graphics card. None of them quotes the request.
const PUBLIC: [&str; 9] = [
    "[AudioDecoder]",
    "[DiT]",
    "[LM]",
    "[Load]",
    "[Pipeline]",
    "[Render]",
    "[Store]",
    "[WeightCtx]",
    "ggml_",
];
const DEVICES: &str = " not found. Available:";
const NO_MEMORY: [&str; 4] = [
    "failed to allocate",
    "ErrorOutOfDeviceMemory",
    "ErrorOutOfHostMemory",
    "not enough space in the buffer",
];
/// The supervisor adds this when a signal ended the engine. Its own exit code is then 1, as after an error.
const CRASHED: &str = "Engine exited: ";
const MAX_LINE_BYTES: u64 = 16 * 1024;

/// Follows the error output of one process while it grows.
pub(super) struct Output {
    source: BufReader<File>,
    line: Vec<u8>,
    pub stages: Stages,
    /// Backends the engine lists when it does not know the requested one.
    pub devices: Option<Vec<String>>,
    pub failure: Option<Failure>,
    /// Only macOS and Linux tell. On Windows the exit code does.
    pub crashed: bool,
}

/// The first message that explains why the engine stopped.
pub(super) struct Failure {
    pub reason: &'static str,
    pub message: String,
}

impl Output {
    pub fn new(source: File, stages: Stages) -> Self {
        Self {
            source: BufReader::new(source),
            line: Vec::new(),
            stages,
            devices: None,
            failure: None,
            crashed: false,
        }
    }

    /// Take in what was printed since the last call and add the public messages to the log.
    /// A log that cannot be written does not fail the song.
    pub fn follow(&mut self, log: &Path) {
        let mut public = String::new();
        if let Err(error) = self.read(&mut public) {
            tracing::warn!(%error, "Could not read the messages of the Labs engine");
        }
        if public.is_empty() {
            return;
        }
        let written = OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
            .and_then(|mut log| log.write_all(public.as_bytes()));
        if let Err(error) = written {
            tracing::warn!(%error, "Could not write the log of the Labs engine");
        }
    }

    /// An unfinished line waits for its end. One without an end would fill the memory and is dropped.
    fn read(&mut self, public: &mut String) -> io::Result<()> {
        loop {
            let mut rest = (&mut self.source).take(MAX_LINE_BYTES);
            if rest.read_until(b'\n', &mut self.line)? == 0 {
                return Ok(());
            }
            if self.line.ends_with(b"\n") {
                let line = String::from_utf8_lossy(&self.line).into_owned();
                self.message(line.trim_end(), public);
            } else if self.line.len() < MAX_LINE_BYTES as usize {
                continue;
            }
            self.line.clear();
        }
    }

    fn message(&mut self, message: &str, public: &mut String) {
        self.stages.read(message);
        if let Some((_, devices)) = message.split_once(DEVICES) {
            self.devices = Some(devices.split_whitespace().map(Into::into).collect());
        }
        self.crashed |= message.contains(CRASHED);
        if self.failure.is_none() {
            self.failure = failure(message);
        }
        if PUBLIC.iter().any(|start| message.starts_with(start)) {
            public.push_str(&without_paths(message));
            public.push('\n');
        }
    }
}

fn failure(message: &str) -> Option<Failure> {
    let reason = if message.contains(DEVICES) {
        "device_unavailable"
    } else if message.starts_with("[GGUF]") && !message.contains(" tensors, data at offset ") {
        "model_invalid"
    } else if NO_MEMORY.iter().any(|text| message.contains(text)) {
        "out_of_memory"
    } else {
        return None;
    };
    Some(Failure {
        reason,
        message: without_paths(message),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Read `printed` in the given pieces, as an engine writes them.
    fn follow(pieces: &[&[u8]]) -> (Output, String) {
        let folder = tempfile::tempdir().unwrap();
        let (printed, log) = (folder.path().join("printed"), folder.path().join("log"));
        let mut engine = File::create(&printed).unwrap();
        let mut output = Output::new(File::open(&printed).unwrap(), Stages::new(30));
        for piece in pieces {
            engine.write_all(piece).unwrap();
            output.follow(&log);
        }
        let logged = std::fs::read_to_string(&log).unwrap_or_default();
        (output, logged)
    }

    #[test]
    fn the_log_never_contains_lyrics_or_paths() {
        let (_, log) = follow(&[b"[Request] Parsed /Users/me/My Songs/request.json\n\
            [BPE] WARNING: unknown token 'secret'\n\
            [GGUF] /Users/me/lm.gguf: 12 tensors, data at offset 64\n\
            [LM] Music: 96 tokens over 1 songs, 47 steps, 3.8 s (80.8 ms/step)\n\
            ggml_vulkan: error at C:\\Users\\me\\ggml-vulkan.cpp:12\n\
            [WAV] Wrote /Users/me/song.wav\n\
            [Synth] Done: 3.8 s of audio -> /Users/me/song.wav\n"]);
        assert_eq!(
            log,
            "[LM] Music: 96 tokens over 1 songs, 47 steps, 3.8 s (80.8 ms/step)\n\
             ggml_vulkan: error at [...]\n"
        );
    }

    #[test]
    fn a_message_that_arrives_in_pieces_is_read_once() {
        let (output, log) = follow(&[b"[LM] Music st", b"ep 100\n[LM] Mus", b"ic step 200"]);
        assert_eq!(log, "[LM] Music step 100\n");
        assert_eq!(output.stages.progress(0).step, Some(100));
    }

    #[test]
    fn output_without_line_ends_does_not_pile_up() {
        let endless = vec![b'x'; 3 * MAX_LINE_BYTES as usize + 5];
        let (output, log) = follow(&[&endless, b"\n[LM] Music step 100\n"]);
        assert!(output.line.is_empty());
        assert_eq!(log, "[LM] Music step 100\n");
    }

    #[test]
    fn the_first_telling_message_names_the_failure() {
        let reason = |printed: &[u8]| follow(&[printed]).0.failure.map(|failure| failure.reason);
        assert_eq!(reason(b"[LM] Music step 100\n"), None);
        assert_eq!(
            reason(b"[GGUF] /m/lm.gguf: 12 tensors, data at offset 64\n"),
            None
        );
        assert_eq!(
            reason(b"--device Vulkan0 not found. Available: CPU\n"),
            Some("device_unavailable")
        );
        assert_eq!(
            reason(b"[GGUF] Cannot open /m/lm.gguf\nggml: failed to allocate buffer\n"),
            Some("model_invalid")
        );
        assert_eq!(
            reason(b"  what():  vk::Device::allocateMemory: ErrorOutOfDeviceMemory\n"),
            Some("out_of_memory")
        );
    }

    #[test]
    fn a_failure_is_reported_without_the_folder() {
        let (output, _) = follow(&[b"[GGUF] FATAL: '/Users/me/My Models/lm.gguf' is truncated\n"]);
        assert_eq!(output.failure.unwrap().message, "[GGUF] FATAL: [...]");
    }

    #[test]
    fn the_engine_lists_its_devices() {
        let (output, _) = follow(&[b"--device none not found. Available: Vulkan0 CPU\n"]);
        assert_eq!(output.devices.unwrap(), ["Vulkan0", "CPU"]);
    }
}
