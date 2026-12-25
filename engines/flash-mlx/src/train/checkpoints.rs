//! The saved steps of one training. Each is a usable adapter; the newest also holds what the
//! optimizer needs to go on.

use super::{
    adapter::Layout,
    events::{Code, Event, Failure},
    files,
    optimizer::Optimizer,
};
use anyhow::{ensure, Context, Result};
use mlx_rs::Array;
use std::{
    fs,
    path::{Path, PathBuf},
};

const WEIGHTS: &str = "adapter_model.safetensors";
const CONFIG: &str = "adapter_config.json";
const OPTIMIZER: &str = "optimizer.safetensors";

pub struct Checkpoints(PathBuf);

impl Checkpoints {
    /// The steps saved below `work`. `identity` stands for everything that shapes the training;
    /// saved steps are only continued with the same.
    pub fn open(work: &Path, identity: &str) -> Result<Self> {
        let checkpoints = Self(work.join("checkpoints"));
        let record = checkpoints.0.join("fingerprint.json");
        if checkpoints.latest().is_some() {
            let known = fs::read_to_string(&record).unwrap_or_default();
            ensure!(known == identity, Failure::from(Code::CheckpointMismatch));
        }
        files::replace(&record, |file| Ok(fs::write(file, identity)?))?;
        Ok(checkpoints)
    }

    fn folder(&self, step: u32) -> PathBuf {
        self.0.join(format!("step-{step}"))
    }

    /// Every step whose weights are there. They are written last.
    fn saved(&self) -> Vec<u32> {
        let entries = fs::read_dir(&self.0).into_iter().flatten().flatten();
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

    pub fn save(&self, layout: &Layout, tensors: &[Array], optimizer: &Optimizer) -> Result<()> {
        let step = optimizer.taken;
        let folder = self.folder(step);
        let earlier = self.saved();
        files::replace(&folder.join(CONFIG), |file| {
            Ok(fs::write(
                file,
                serde_json::to_vec_pretty(&layout.config())?,
            )?)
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
        files::replace(&folder.join(WEIGHTS), |file| {
            Ok(Array::save_safetensors(layout.named(tensors), None, file)?)
        })?;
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
    pub fn restore(
        &self,
        layout: &Layout,
        tensors: &mut Vec<Array>,
        optimizer: &mut Optimizer,
    ) -> Result<()> {
        let Some(step) = self.latest() else {
            return Ok(());
        };
        let folder = self.folder(step);
        let mut state = Array::load_safetensors(folder.join(OPTIMIZER))?;
        *tensors = layout.load(&folder.join(WEIGHTS))?;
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
    use crate::model::lora::Source;

    fn projections() -> Vec<(String, [i32; 2])> {
        vec![
            ("0.mlp.up_proj".into(), [6, 4]),
            ("3.self_attn.q_proj".into(), [4, 4]),
            ("4.linear_attn.in_proj_a".into(), [2, 4]),
        ]
    }

    fn same(left: &[Array], right: &[Array]) -> bool {
        let mut pairs = left.iter().zip(right);
        pairs.all(|(left, right)| left.all_close(right, 0.0, 0.0, None).unwrap())
    }

    #[test]
    fn a_training_goes_on_from_its_newest_step_and_only_with_the_same_input() {
        let work = std::env::temp_dir().join(format!("flash-checkpoints-{}", std::process::id()));
        let (layout, mut tensors) = Layout::start(projections(), 2, 4, 1).unwrap();
        let mut optimizer = Optimizer::new(&tensors, 0.1, 10).unwrap();
        let checkpoints = Checkpoints::open(&work, "one").unwrap();
        for _ in 0..2 {
            let gradients = tensors.clone();
            optimizer.step(&mut tensors, &gradients).unwrap();
            checkpoints.save(&layout, &tensors, &optimizer).unwrap();
        }
        assert!(!work.join("checkpoints/step-1").join(OPTIMIZER).exists());

        let (_, mut restored) = Layout::start(projections(), 2, 4, 9).unwrap();
        let mut state = Optimizer::new(&restored, 0.1, 10).unwrap();
        let again = Checkpoints::open(&work, "one").unwrap();
        again.restore(&layout, &mut restored, &mut state).unwrap();
        assert_eq!(state.taken, 2);
        assert!(same(&restored, &tensors) && same(&state.means, &optimizer.means));
        assert!(same(&state.powers, &optimizer.powers));
        assert!(Checkpoints::open(&work, "other").is_err());

        let (weights, _) = again.publish(&work.join("output")).unwrap();
        let pairs = Source::open(weights, 1.0).unwrap().load().unwrap();
        let names: Vec<_> = pairs.keys().map(String::as_str).collect();
        assert_eq!(names, ["0.mlp.up_proj", "3.self_attn.q_proj"]);
        fs::remove_dir_all(work).unwrap();
    }
}
