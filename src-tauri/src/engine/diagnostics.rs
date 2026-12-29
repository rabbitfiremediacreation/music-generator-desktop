use crate::error::{message, Error};
use std::{
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

const READ_LIMIT: u64 = 200_000;

// OwnedProcess merges stdout and stderr into one log per engine on every platform.
// Capture per run, never attribute an earlier job's memory error to this one.
pub(super) struct EngineLog {
    path: PathBuf,
    offset: u64,
}

impl EngineLog {
    pub fn capture(path: &Path) -> Self {
        Self {
            path: path.to_owned(),
            offset: path.metadata().map(|m| m.len()).unwrap_or(0),
        }
    }

    /// Replace a generic engine failure with the cause the engine logged during this run.
    pub fn explain(&self, error: Error) -> Error {
        if matches!(error, Error::Cancelled | Error::EngineTimeout { .. }) {
            return error;
        }
        self.cause(&error.to_string()).unwrap_or(error)
    }

    fn cause(&self, error: &str) -> Option<Error> {
        let text = format!("{error}\n{}", self.new_lines()).to_lowercase();
        if ["exceeds silence_latent", "of the longest song"]
            .iter()
            .any(|s| text.contains(s))
        {
            Some(message("Der Song ist für die Klangerzeugung zu lang (über 10 Minuten). Bitte eine kürzere Länge wählen. / The song is too long for synthesis (over 10 minutes). Please choose a shorter length."))
        } else if [
            "out of memory",
            "failed to allocate",
            "outofdevicememory",
            "outofhostmemory",
            "insufficient memory",
        ]
        .iter()
        .any(|s| text.contains(s))
        {
            Some(Error::OutOfMemory)
        } else {
            None
        }
    }

    /// Read the end of this run's output, where an engine names the reason it stopped. A log
    /// shortened since `capture` starts with older lines, so then only the error itself counts.
    fn new_lines(&self) -> String {
        let mut bytes = Vec::new();
        if let Ok(mut file) = File::open(&self.path) {
            let size = file.metadata().map(|m| m.len()).unwrap_or(0);
            let start = self.offset.min(size).max(size.saturating_sub(READ_LIMIT));
            if file.seek(SeekFrom::Start(start)).is_ok() {
                let _ = file.take(READ_LIMIT).read_to_end(&mut bytes);
            }
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn only_new_engine_lines_explain_failures() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ace-server.log");
        std::fs::write(&path, "old: out of memory\n").unwrap();
        let mark = EngineLog::capture(&path);
        assert!(mark.cause("unrelated failure").is_none());
        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap();
        writeln!(file, "new: vk::OutOfDeviceMemory").unwrap();
        assert!(mark
            .cause("failed")
            .unwrap()
            .to_string()
            .contains("Not enough memory"));
        let next = EngineLog::capture(&path);
        assert!(next.cause("unrelated failure").is_none());
        writeln!(file, "new: exceeds silence_latent").unwrap();
        assert!(next
            .cause("failed")
            .unwrap()
            .to_string()
            .contains("over 10 minutes"));
        assert!(mark
            .cause("failed")
            .unwrap()
            .to_string()
            .contains("over 10 minutes"));
    }

    #[test]
    fn missing_and_truncated_logs_and_direct_engine_errors_are_handled() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("ace-server.log");
        let mark = EngineLog::capture(&path);
        assert!(mark.cause("unknown error").is_none());
        std::fs::write(&path, "failed to allocate\n").unwrap();
        assert!(mark.cause("failed").is_some());
        let mark = EngineLog::capture(&path);
        std::fs::write(&path, "out of memory").unwrap();
        assert!(mark.cause("failed").is_none());
        std::fs::remove_file(&path).unwrap();
        assert!(mark
            .cause("Engine HTTP 500: exceeds silence_latent")
            .is_some());
        for refusal in [
            "[Resolve-T] FATAL: duration 601.0s exceeds the 600s of the longest song",
            "[Resolve-T] FATAL: 3001 audio codes exceed the 3000 of the longest song",
        ] {
            assert!(mark
                .cause(refusal)
                .unwrap()
                .to_string()
                .contains("over 10 minutes"));
        }
        assert!(mark.cause("generic failure").is_none());
        assert!(matches!(
            mark.cause("vk::Device::allocateMemory: ErrorOutOfHostMemory"),
            Some(Error::OutOfMemory)
        ));
    }
}
