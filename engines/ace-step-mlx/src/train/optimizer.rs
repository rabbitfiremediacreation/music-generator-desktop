//! AdamW with a warm-up, a falling learning rate and a limit for the gradient, exactly as the
//! Python trainer configures PyTorch's.

use anyhow::{Context, Result};
use mlx_rs::{error, ops, transforms::compile::compile, Array};
use std::{f64::consts::PI, path::Path};

const MEAN_DECAY: f32 = 0.9;
const POWER_DECAY: f32 = 0.999;
const WEIGHT_DECAY: f32 = 0.01;
const EPSILON: f32 = 1e-8;
const LARGEST_NORM: f32 = 1.0;
/// Steps of the warm-up, or a tenth of a short training.
const WARM_UP: u32 = 100;
/// Share of the learning rate at the first step.
const FIRST: f64 = 0.1;
/// What is left of the learning rate at the end.
const FLOOR: f64 = 0.01;

/// The learning rate of step `step`, counted from 0, as a share of the highest one.
fn schedule(step: u32, steps: u32) -> f64 {
    let warm_up = WARM_UP.min((steps / 10).max(1));
    if step < warm_up {
        return FIRST + (1.0 - FIRST) * f64::from(step) / f64::from(warm_up);
    }
    let progress = f64::from(step - warm_up) / f64::from((steps - warm_up).max(1));
    FLOOR + (1.0 - FLOOR) * 0.5 * (1.0 + (PI * progress).cos())
}

fn number(value: f32) -> Array {
    Array::from_f32(value)
}

/// The length of all gradients together.
fn length(gradients: &[Array]) -> error::Result<Array> {
    let mut power = number(0.0);
    for gradient in gradients {
        power += gradient.square()?.sum(None)?;
    }
    power.sqrt()
}

/// One step as a pure function. `arrays` holds the learning rate, both corrections for the
/// short past and then all tensors, gradients, means and powers. The result is the length of
/// the gradients followed by the new tensors, means and powers.
fn update(arrays: &[Array]) -> error::Result<Vec<Array>> {
    let (numbers, arrays) = arrays.split_at(3);
    let [rate, mean_share, power_share] = [&numbers[0], &numbers[1], &numbers[2]];
    let count = arrays.len() / 4;
    let part = |index: usize| &arrays[index * count..(index + 1) * count];
    let [tensors, gradients, means, powers] = [0, 1, 2, 3].map(part);

    let length = length(gradients)?;
    let limit = ops::minimum(number(LARGEST_NORM) / (&length + number(1e-6)), number(1.0))?;
    let (mut moved, mut new_means, mut new_powers) = (Vec::new(), Vec::new(), Vec::new());
    for index in 0..count {
        let gradient = &gradients[index] * &limit;
        let mean = &means[index] * number(MEAN_DECAY) + &gradient * number(1.0 - MEAN_DECAY);
        let power =
            &powers[index] * number(POWER_DECAY) + gradient.square()? * number(1.0 - POWER_DECAY);
        let spread = (&power / power_share).sqrt()? + number(EPSILON);
        let kept = &tensors[index] * (number(1.0) - rate * number(WEIGHT_DECAY));
        moved.push(kept - rate * (&mean / mean_share) / spread);
        new_means.push(mean);
        new_powers.push(power);
    }
    Ok([vec![length], moved, new_means, new_powers].concat())
}

type Compiled = Box<dyn FnMut(&[Array]) -> error::Result<Vec<Array>>>;

pub struct Optimizer {
    rate: f64,
    steps: u32,
    /// Steps already taken.
    pub taken: u32,
    /// Running means of the gradients and of their squares.
    pub means: Vec<Array>,
    pub powers: Vec<Array>,
    update: Compiled,
}

impl Optimizer {
    pub fn new(tensors: &[Array], rate: f32, steps: u32) -> Result<Self> {
        let zeros = || {
            let zeros = tensors.iter().map(ops::zeros_like);
            zeros.collect::<Result<Vec<_>, _>>()
        };
        let mut update = compile(update, None);
        Ok(Self {
            rate: rate.into(),
            steps,
            taken: 0,
            means: zeros()?,
            powers: zeros()?,
            update: Box::new(move |arrays| update(arrays)),
        })
    }

    /// Change `tensors` against their gradients and return the length of these, everything still
    /// to be computed.
    pub fn step(&mut self, tensors: &mut Vec<Array>, gradients: Vec<Array>) -> Result<Array> {
        let rate = self.rate * schedule(self.taken, self.steps);
        self.taken += 1;
        let share = |decay: f32| 1.0 - f64::from(decay).powi(self.taken as i32);
        let numbers = [rate, share(MEAN_DECAY), share(POWER_DECAY)];
        let arrays: Vec<Array> = numbers
            .map(|value| number(value as f32))
            .into_iter()
            .chain(tensors.drain(..))
            .chain(gradients)
            .chain(self.means.drain(..))
            .chain(self.powers.drain(..))
            .collect();
        let mut updated = (self.update)(&arrays)?;
        let count = self.count(&updated);
        self.powers = updated.split_off(1 + 2 * count);
        self.means = updated.split_off(1 + count);
        *tensors = updated.split_off(1);
        Ok(updated.remove(0))
    }

    fn count(&self, updated: &[Array]) -> usize {
        (updated.len() - 1) / 3
    }

    /// Write what is needed to go on after the last step.
    pub fn save(&self, file: &Path) -> Result<()> {
        let named = [("mean", &self.means), ("power", &self.powers)];
        let named = named.into_iter().flat_map(|(kind, tensors)| {
            let tensors = tensors.iter().enumerate();
            tensors.map(move |(index, tensor)| (format!("{kind}.{index}"), tensor))
        });
        Ok(Array::save_safetensors(named, None, file)?)
    }

    /// Go on after step `taken` with what was saved then.
    pub fn restore(&mut self, file: &Path, taken: u32) -> Result<()> {
        let mut saved = Array::load_safetensors(file)?;
        let mut take = |kind: &str, tensors: &mut Vec<Array>| -> Result<()> {
            let names = (0..tensors.len()).map(|index| format!("{kind}.{index}"));
            let tensor = names.map(|name| saved.remove(&name));
            let restored = tensor.collect::<Option<_>>();
            *tensors = restored.context("The saved optimizer is incomplete")?;
            Ok(())
        };
        take("mean", &mut self.means)?;
        take("power", &mut self.powers)?;
        self.taken = taken;
        Ok(())
    }

    /// Everything a step changes besides the tensors themselves.
    pub fn arrays(&self) -> impl Iterator<Item = &Array> {
        self.means.iter().chain(&self.powers)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Values of PyTorch's schedulers as the Python trainer builds them.
    #[test]
    fn the_rate_is_the_one_of_the_python_trainer() {
        for (step, steps, right) in [
            (0, 1500, 0.1),
            (1, 1500, 0.109),
            (99, 1500, 0.991),
            (100, 1500, 1.0),
            (800, 1500, 0.505),
            (1499, 1500, 0.010001),
            (1, 30, 0.4),
            (3, 30, 1.0),
            (15, 30, 0.590956),
            (29, 30, 0.013347),
        ] {
            let share = schedule(step, steps);
            assert!((share - right).abs() < 1e-6, "{step} of {steps}: {share}");
        }
    }

    /// Reference values of `torch.optim.AdamW` after `clip_grad_norm_`, see `docs/lora-training`.
    #[test]
    fn long_gradients_are_shortened_before_the_step() {
        let mut tensors = vec![Array::from_slice(&[1.0_f32, -2.0], &[2])];
        let gradients = vec![Array::from_slice(&[300.0_f32, -400.0], &[2])];
        let mut optimizer = Optimizer::new(&tensors, 0.1, 1).unwrap();
        let length = optimizer.step(&mut tensors, gradients).unwrap();
        assert_eq!(length.item_exact::<f32>(), 500.0);
        let means = optimizer.means[0].as_slice::<f32>();
        assert!((means[0] - 0.06).abs() < 1e-5 && (means[1] + 0.08).abs() < 1e-5);
        let values = tensors[0].as_slice::<f32>();
        assert!((values[0] - 0.9890).abs() < 2e-3, "{values:?}");
    }

    #[test]
    fn a_saved_state_goes_on_as_if_nothing_had_happened() {
        let start = || vec![Array::from_slice(&[1.0_f32, -2.0], &[2])];
        let mut tensors = start();
        let mut optimizer = Optimizer::new(&tensors, 0.1, 10).unwrap();
        let mut learn = |optimizer: &mut Optimizer| {
            let gradients = tensors.clone();
            optimizer.step(&mut tensors, gradients).unwrap();
        };
        learn(&mut optimizer);
        let name = format!("ace-optimizer-{}.safetensors", std::process::id());
        let file = std::env::temp_dir().join(name);
        optimizer.save(&file).unwrap();
        let mut restored = Optimizer::new(&start(), 0.1, 10).unwrap();
        restored.restore(&file, 1).unwrap();
        assert_eq!(restored.taken, optimizer.taken);
        for (left, right) in restored.arrays().zip(optimizer.arrays()) {
            assert_eq!(left.as_slice::<f32>(), right.as_slice::<f32>());
        }
        std::fs::remove_file(file).unwrap();
    }

    /// Minimizing the distance to a target ends near it.
    #[test]
    fn repeated_steps_find_a_minimum() {
        let target = Array::from_slice(&[0.5_f32, -0.25], &[2]);
        let mut tensors = vec![Array::zeros::<f32>(&[2]).unwrap()];
        let mut optimizer = Optimizer::new(&tensors, 0.05, 300).unwrap();
        for _ in 0..300 {
            let gradient = &tensors[0] - &target;
            optimizer.step(&mut tensors, vec![gradient]).unwrap();
        }
        let error = (&tensors[0] - &target).abs().unwrap().max(None).unwrap();
        assert!(error.item_exact::<f32>() < 0.01);
    }
}
