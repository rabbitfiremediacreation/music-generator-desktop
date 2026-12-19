use super::layout::Layout;
use crate::error::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Durable link between an accepted song and its service session.
///
/// The request is recorded before it is sent. A missing session id therefore means that the
/// outcome is unknown and must be looked up before anything is generated again.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(super) struct Job {
    pub session: Option<String>,
    /// Sessions with the same seed that existed before the request was sent.
    #[serde(default)]
    pub earlier: Vec<String>,
}

pub(super) struct Jobs {
    folder: PathBuf,
}

impl Jobs {
    pub fn new(layout: &Layout) -> Self {
        Self {
            folder: layout.jobs(),
        }
    }

    /// Song ids come from the database and consist of hexadecimal digits.
    fn file(&self, song: &str) -> PathBuf {
        self.folder.join(format!("{song}.json"))
    }

    pub fn get(&self, song: &str) -> Option<Job> {
        serde_json::from_slice(&std::fs::read(self.file(song)).ok()?).ok()
    }

    pub fn put(&self, song: &str, job: &Job) -> Result<()> {
        std::fs::create_dir_all(&self.folder)?;
        let temporary = self.file(song).with_extension("tmp");
        std::fs::write(&temporary, serde_json::to_vec(job)?)?;
        std::fs::rename(temporary, self.file(song))?;
        Ok(())
    }

    pub fn remove(&self, song: &str) {
        let _ = std::fs::remove_file(self.file(song));
    }
}
