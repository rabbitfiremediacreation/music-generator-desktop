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
    /// Sessions that cannot answer this request: those with the same seed that existed before it
    /// was sent, and those confirmed for other songs since.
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

    /// Link `song` to its session, which no other song may take for its own lost request.
    pub fn confirm(&self, song: &str, session: &str) -> Result<()> {
        for (other, mut job) in self.unconfirmed() {
            if other != song && !job.earlier.iter().any(|known| known == session) {
                job.earlier.push(session.into());
                self.put(&other, &job)?;
            }
        }
        let job = Job {
            session: Some(session.into()),
            ..Default::default()
        };
        self.put(song, &job)
    }

    /// Songs whose request may or may not have arrived.
    fn unconfirmed(&self) -> Vec<(String, Job)> {
        let entries = std::fs::read_dir(&self.folder).into_iter().flatten();
        entries
            .flatten()
            .filter_map(|entry| {
                let file = entry.file_name().into_string().ok()?;
                let song = file.strip_suffix(".json")?;
                let job = self.get(song).filter(|job| job.session.is_none())?;
                Some((song.to_owned(), job))
            })
            .collect()
    }

    pub fn remove(&self, song: &str) {
        let _ = std::fs::remove_file(self.file(song));
    }
}
