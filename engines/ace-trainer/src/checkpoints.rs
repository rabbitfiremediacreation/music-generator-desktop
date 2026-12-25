//! Everything needed to go on with a training. Deleting the folder starts over and keeps the cache.
use crate::{
    adapter, base,
    cache::Song,
    events::{self, Event},
    failure::{Code, Failure, Result},
    files,
    request::Options,
};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

const FINGERPRINT: &str = "fingerprint.json";
/// The folder of a step on its way. It never counts as one.
const DRAFT: &str = "partial";

pub struct Checkpoints {
    folder: PathBuf,
}

impl Checkpoints {
    /// Open the checkpoints of exactly this training. Those of another one are left alone.
    pub fn open(work: &Path, songs: &[Song], options: &Options) -> Result<Self> {
        let checkpoints = Self {
            folder: work.join("checkpoints"),
        };
        fs::create_dir_all(&checkpoints.folder)?;
        let keys: Vec<_> = songs.iter().map(|song| &song.key).collect();
        let identity = json!({"base": base::REVISION, "items": keys, "options": options});
        let record = checkpoints.folder.join(FINGERPRINT);
        let known = fs::read(&record).ok();
        let known = known.and_then(|known| serde_json::from_slice::<Value>(&known).ok());
        if checkpoints.steps().next().is_some() && known.as_ref() != Some(&identity) {
            return Err(Failure::new(Code::CheckpointMismatch).into());
        }
        files::write_json(&record, &identity)?;
        Ok(checkpoints)
    }

    pub fn step(&self, step: u32) -> PathBuf {
        self.folder.join(format!("step-{step}"))
    }

    /// What `ace-train` needs to go on exactly after a step.
    pub fn state(&self, step: u32) -> PathBuf {
        self.folder.join(format!("state-{step}.bin"))
    }

    /// The numbers of everything called like `prefix<number>suffix`.
    fn numbers<'a>(&self, prefix: &'a str, suffix: &'a str) -> impl Iterator<Item = u32> + 'a {
        let entries = fs::read_dir(&self.folder).into_iter().flatten().flatten();
        entries.filter_map(move |entry| {
            let name = entry.file_name();
            let number = name.to_str()?.strip_prefix(prefix)?.strip_suffix(suffix)?;
            number.parse().ok()
        })
    }

    fn steps(&self) -> impl Iterator<Item = u32> + '_ {
        self.numbers("step-", "")
            .filter(|step| adapter::is_complete(&self.step(*step)))
    }

    /// The step a run goes on after: the last one, or else the highest with a state.
    pub fn reached(&self, last: u32) -> u32 {
        let usable = |step: &u32| *step == last || self.state(*step).is_file();
        self.steps().filter(usable).max().unwrap_or(0)
    }

    /// Keep an exported adapter and the state that belongs to it, and report them. An older state
    /// is only removed once the new one is in place.
    pub fn keep(&self, step: u32, export: &Path, state: &Path) -> Result<()> {
        let (draft, folder) = (self.folder.join(DRAFT), self.step(step));
        files::empty_folder(&draft)?;
        adapter::adopt(export, &draft)?;
        files::remove_folder(&folder)?;
        fs::rename(draft, &folder)?;
        fs::rename(state, self.state(step))?;
        self.remove_states(Some(step))?;
        events::report(&Event::Checkpoint {
            step,
            folder: &folder,
        });
        Ok(())
    }

    /// The states are large. A finished training needs none.
    pub fn remove_states(&self, except: Option<u32>) -> Result<()> {
        let steps: Vec<_> = self.numbers("state-", ".bin").collect();
        for step in steps.into_iter().filter(|step| Some(*step) != except) {
            files::remove_file(&self.state(step))?;
        }
        Ok(())
    }

    /// Hand the adapter of a step over as the result.
    pub fn publish(&self, step: u32, output: &Path) -> Result<()> {
        fs::create_dir_all(output)?;
        for name in [adapter::CONFIG, adapter::WEIGHTS] {
            files::share(&self.step(step).join(name), &output.join(name))?;
        }
        Ok(())
    }
}
