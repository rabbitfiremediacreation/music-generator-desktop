//! The saved steps of one training. Each is a usable adapter. What the optimizer needs to go on
//! from the newest is kept apart from them, so it can go once the training is finished.

use crate::{
    events::{Code, Event, Failure},
    files,
};
use anyhow::{ensure, Context, Result};
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
};

const WEIGHTS: &str = "adapter_model.safetensors";
const CONFIG: &str = "adapter_config.json";

pub struct Checkpoints {
    adapters: PathBuf,
    states: PathBuf,
}

/// The files of the newest step.
#[derive(Debug, PartialEq)]
pub struct Saved {
    pub step: u32,
    pub weights: PathBuf,
    pub optimizer: PathBuf,
}

impl Checkpoints {
    /// The steps saved below `work`. `identity` stands for everything that shapes the training;
    /// saved steps are only continued with the same.
    pub fn open(work: &Path, identity: &str) -> Result<Self> {
        let checkpoints = Self {
            adapters: work.join("checkpoints"),
            states: work.join("state"),
        };
        let record = checkpoints.adapters.join("fingerprint.json");
        if checkpoints.latest().is_some() {
            let known = fs::read_to_string(&record).unwrap_or_default();
            ensure!(known == identity, Failure::from(Code::CheckpointMismatch));
        }
        files::replace(&record, |file| Ok(fs::write(file, identity)?))?;
        Ok(checkpoints)
    }

    fn folder(&self, step: u32) -> PathBuf {
        self.adapters.join(format!("step-{step}"))
    }

    fn state(&self, step: u32) -> PathBuf {
        self.states.join(format!("step-{step}.safetensors"))
    }

    /// Delete every state but the one of `step`.
    fn forget_states_except(&self, step: u32) {
        let kept = self.state(step);
        let files = fs::read_dir(&self.states).into_iter().flatten().flatten();
        for file in files.map(|entry| entry.path()).filter(|file| *file != kept) {
            let _ = fs::remove_file(file);
        }
    }

    /// Every step whose weights are there. They are written last.
    fn steps(&self) -> Vec<u32> {
        let entries = fs::read_dir(&self.adapters).into_iter().flatten().flatten();
        let steps = entries.filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let step = name.strip_prefix("step-")?.parse().ok()?;
            entry.path().join(WEIGHTS).is_file().then_some(step)
        });
        steps.collect()
    }

    pub fn latest(&self) -> Option<Saved> {
        let step = self.steps().into_iter().max()?;
        let folder = self.folder(step);
        Some(Saved {
            step,
            weights: folder.join(WEIGHTS),
            optimizer: self.state(step),
        })
    }

    /// Save a step with the configuration of its adapter. `weights` and `optimizer` write one
    /// safetensors file each.
    pub fn save(
        &self,
        step: u32,
        config: &Value,
        weights: impl FnOnce(&Path) -> Result<()>,
        optimizer: impl FnOnce(&Path) -> Result<()>,
    ) -> Result<()> {
        let folder = self.folder(step);
        files::replace(&folder.join(CONFIG), |file| {
            Ok(fs::write(file, serde_json::to_vec_pretty(config)?)?)
        })?;
        files::replace(&self.state(step), optimizer)?;
        files::replace(&folder.join(WEIGHTS), weights)?;
        self.forget_states_except(step);
        Event::Checkpoint {
            step,
            folder: &folder,
        }
        .print();
        Ok(())
    }

    /// Hand the newest step over as the result: its weights and configuration.
    pub fn publish(&self, output: &Path) -> Result<(PathBuf, PathBuf)> {
        let newest = self.latest().context("Nothing was saved")?;
        let (weights, config) = (output.join(WEIGHTS), output.join(CONFIG));
        files::share(&newest.weights.with_file_name(CONFIG), &config)?;
        files::share(&newest.weights, &weights)?;
        Ok((weights, config))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_training_goes_on_from_its_newest_step_and_only_with_the_same_input() {
        let work = std::env::temp_dir().join(format!("kit-checkpoints-{}", std::process::id()));
        let checkpoints = Checkpoints::open(&work, "one").unwrap();
        assert_eq!(checkpoints.latest(), None);
        for step in [9, 10] {
            let write = |text: &'static str| {
                move |file: &Path| Ok(fs::write(file, format!("{text} {step}"))?)
            };
            let config = json!({"r": 2});
            checkpoints
                .save(step, &config, write("weights"), write("optimizer"))
                .unwrap();
        }
        let newest = Checkpoints::open(&work, "one").unwrap().latest().unwrap();
        assert_eq!(newest.step, 10);
        assert_eq!(
            fs::read_to_string(newest.optimizer).unwrap(),
            "optimizer 10"
        );
        assert!(!checkpoints.state(9).exists());
        assert!(checkpoints.folder(9).join(WEIGHTS).exists());
        assert!(Checkpoints::open(&work, "other").is_err());

        let (weights, config) = checkpoints.publish(&work.join("output")).unwrap();
        assert_eq!(fs::read_to_string(weights).unwrap(), "weights 10");
        assert_eq!(fs::read_to_string(config).unwrap(), "{\n  \"r\": 2\n}");
        fs::remove_dir_all(work).unwrap();
    }
}
