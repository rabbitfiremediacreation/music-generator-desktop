//! The saved steps of one training. Each is a usable adapter; the newest also holds what the
//! optimizer needs to go on.

use super::{
    adapter,
    events::{Code, Event, Failure},
    files,
    optimizer::Optimizer,
};
use anyhow::{ensure, Context, Result};
use mlx_rs::Array;
use serde_json::Value;
use std::{
    fs,
    path::{Path, PathBuf},
};

const WEIGHTS: &str = "adapter_model.safetensors";
const CONFIG: &str = "adapter_config.json";
const OPTIMIZER: &str = "optimizer.safetensors";

pub struct Checkpoints {
    root: PathBuf,
    /// Configuration of the adapter, the same for every step.
    config: Value,
}

impl Checkpoints {
    /// The steps saved below `work`. `identity` stands for everything that shapes the training;
    /// saved steps are only continued with the same.
    pub fn open(work: &Path, identity: &str, config: Value) -> Result<Self> {
        let root = work.join("checkpoints");
        let checkpoints = Self { root, config };
        let record = checkpoints.root.join("fingerprint.json");
        if checkpoints.latest().is_some() {
            let known = fs::read_to_string(&record).unwrap_or_default();
            ensure!(known == identity, Failure::from(Code::CheckpointMismatch));
        }
        files::replace(&record, |file| Ok(fs::write(file, identity)?))?;
        Ok(checkpoints)
    }

    fn folder(&self, step: u32) -> PathBuf {
        self.root.join(format!("step-{step}"))
    }

    /// Every step whose weights are there. They are written last.
    fn saved(&self) -> Vec<u32> {
        let entries = fs::read_dir(&self.root).into_iter().flatten().flatten();
        let steps = entries.filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let step = name.strip_prefix("step-")?.parse().ok()?;
            entry.path().join(WEIGHTS).is_file().then_some(step)
        });
        steps.collect()
    }

    pub fn latest(&self) -> Option<u32> {
        self.saved().into_iter().max()
    }

    pub fn save(&self, tensors: &[Array], optimizer: &Optimizer) -> Result<()> {
        let step = optimizer.taken;
        let folder = self.folder(step);
        let earlier = self.saved();
        files::replace(&folder.join(CONFIG), |file| {
            Ok(fs::write(file, serde_json::to_vec_pretty(&self.config)?)?)
        })?;
        files::replace(&folder.join(OPTIMIZER), |file| {
            let named = |kind: &str, tensors: &[Array]| {
                let names = (0..).map(|index| format!("{kind}.{index}"));
                names.zip(tensors.to_vec()).collect::<Vec<_>>()
            };
            let mut state = named("mean", &optimizer.means);
            state.extend(named("power", &optimizer.powers));
            Ok(Array::save_safetensors(state, None, file)?)
        })?;
        files::replace(&folder.join(WEIGHTS), |file| adapter::save(tensors, file))?;
        for step in earlier.into_iter().filter(|earlier| *earlier != step) {
            let _ = fs::remove_file(self.folder(step).join(OPTIMIZER));
        }
        Event::Checkpoint {
            step,
            folder: &folder,
        }
        .print();
        Ok(())
    }

    /// Put the newest step into `tensors` and `optimizer`, if there is one.
    pub fn restore(&self, tensors: &mut Vec<Array>, optimizer: &mut Optimizer) -> Result<()> {
        let Some(step) = self.latest() else {
            return Ok(());
        };
        let folder = self.folder(step);
        let mut state = Array::load_safetensors(folder.join(OPTIMIZER))?;
        *tensors = adapter::load(&folder.join(WEIGHTS))?;
        let mut take = |kind: &str| -> Result<Vec<Array>> {
            let state = (0..tensors.len()).map(|index| state.remove(&format!("{kind}.{index}")));
            state
                .collect::<Option<_>>()
                .context("The saved optimizer is incomplete")
        };
        (optimizer.means, optimizer.powers) = (take("mean")?, take("power")?);
        optimizer.taken = step;
        Ok(())
    }

    /// Hand the newest step over as the result: its weights and configuration.
    pub fn publish(&self, output: &Path) -> Result<(PathBuf, PathBuf)> {
        let folder = self.folder(self.latest().context("Nothing was saved")?);
        let (weights, config) = (output.join(WEIGHTS), output.join(CONFIG));
        files::share(&folder.join(CONFIG), &config)?;
        files::share(&folder.join(WEIGHTS), &weights)?;
        Ok((weights, config))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::adapter::{start, PAIRS};
    use serde_json::json;

    fn tensors(seed: u64) -> Vec<Array> {
        start(&[[3, 4]; PAIRS], 2, seed).unwrap()
    }

    fn same(left: &[Array], right: &[Array]) -> bool {
        let mut pairs = left.iter().zip(right);
        pairs.all(|(left, right)| left.all_close(right, 0.0, 0.0, None).unwrap())
    }

    #[test]
    fn a_training_goes_on_from_its_newest_step_and_only_with_the_same_input() {
        let work = std::env::temp_dir().join(format!("ace-checkpoints-{}", std::process::id()));
        let open = |identity| Checkpoints::open(&work, identity, json!({"r": 2}));
        let mut trained = tensors(1);
        let mut optimizer = Optimizer::new(&trained, 0.1, 10).unwrap();
        let checkpoints = open("one").unwrap();
        for _ in 0..2 {
            let gradients = trained.clone();
            optimizer.step(&mut trained, gradients).unwrap();
            checkpoints.save(&trained, &optimizer).unwrap();
        }
        assert!(!work.join("checkpoints/step-1").join(OPTIMIZER).exists());

        let mut restored = tensors(9);
        let mut state = Optimizer::new(&restored, 0.1, 10).unwrap();
        let again = open("one").unwrap();
        again.restore(&mut restored, &mut state).unwrap();
        assert_eq!(state.taken, 2);
        assert!(same(&restored, &trained) && same(&state.means, &optimizer.means));
        assert!(same(&state.powers, &optimizer.powers));
        assert!(open("other").is_err());

        let (weights, config) = again.publish(&work.join("output")).unwrap();
        assert!(same(&adapter::load(&weights).unwrap(), &trained));
        assert_eq!(fs::read_to_string(config).unwrap(), "{\n  \"r\": 2\n}");
        fs::remove_dir_all(work).unwrap();
    }
}
