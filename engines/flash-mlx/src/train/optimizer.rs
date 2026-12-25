//! AdamW with a warm-up, a falling learning rate and a limit for the gradient.

use anyhow::{ensure, Context, Result};
use mlx_rs::{ops, transforms::eval, Array};
use std::{f32::consts::PI, path::Path};
use training_kit::events::{Code, Failure};

const MEAN_DECAY: f32 = 0.9;
const POWER_DECAY: f32 = 0.999;
const WEIGHT_DECAY: f32 = 0.01;
const EPSILON: f32 = 1e-8;
const LARGEST_NORM: f32 = 1.0;
/// Steps of the warm-up, or a tenth of a short training.
const WARM_UP: u32 = 50;
/// What is left of the learning rate at the end.
const FLOOR: f32 = 0.1;

/// The learning rate of step `step`, counted from 0, as a share of the highest one.
fn schedule(step: u32, steps: u32) -> f32 {
    let warm_up = WARM_UP.min(steps / 10).max(1);
    if step < warm_up {
        return (step + 1) as f32 / warm_up as f32;
    }
    let progress = (step - warm_up) as f32 / (steps - warm_up).max(1) as f32;
    FLOOR + (1.0 - FLOOR) * 0.5 * (1.0 + (PI * progress).cos())
}

pub struct Optimizer {
    rate: f32,
    steps: u32,
    /// Steps already taken.
    pub taken: u32,
    /// Running means of the gradients and of their squares.
    pub means: Vec<Array>,
    pub powers: Vec<Array>,
}

fn number(value: f32) -> Array {
    Array::from_f32(value)
}

/// The factor that brings all gradients together to at most the largest norm. Damaged gradients
/// end the training before they reach a saved step.
fn limit(gradients: &[Array]) -> Result<Array> {
    let mut power = number(0.0);
    for gradient in gradients {
        power += gradient.square()?.sum(None)?;
    }
    ensure!(
        power.item_exact::<f32>().is_finite(),
        Failure::from(Code::TrainingDiverged)
    );
    let factor = number(LARGEST_NORM) / (power.sqrt()? + number(1e-6));
    Ok(ops::minimum(factor, number(1.0))?)
}

impl Optimizer {
    pub fn new(tensors: &[Array], rate: f32, steps: u32) -> Result<Self> {
        let zeros = || {
            let zeros = tensors.iter().map(ops::zeros_like);
            zeros.collect::<Result<Vec<_>, _>>()
        };
        Ok(Self {
            rate,
            steps,
            taken: 0,
            means: zeros()?,
            powers: zeros()?,
        })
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

    /// Change `tensors` against their gradients.
    pub fn step(&mut self, tensors: &mut [Array], gradients: &[Array]) -> Result<()> {
        let limit = limit(gradients)?;
        let rate = self.rate * schedule(self.taken, self.steps);
        self.taken += 1;
        let share = |decay: f32| 1.0 - decay.powi(self.taken as i32);
        let (mean_share, power_share) = (share(MEAN_DECAY), share(POWER_DECAY));
        let averages = self.means.iter_mut().zip(&mut self.powers);
        for ((tensor, gradient), (mean, power)) in tensors.iter_mut().zip(gradients).zip(averages) {
            let gradient = gradient * &limit;
            *mean = &*mean * number(MEAN_DECAY) + &gradient * number(1.0 - MEAN_DECAY);
            *power = &*power * number(POWER_DECAY) + gradient.square()? * number(1.0 - POWER_DECAY);
            let spread = (&*power / number(power_share)).sqrt()? + number(EPSILON);
            let change = &*mean / number(mean_share) / spread;
            *tensor = &*tensor * number(1.0 - rate * WEIGHT_DECAY) - change * number(rate);
        }
        Ok(eval(tensors.iter().chain(&self.means).chain(&self.powers))?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damaged_gradients_leave_everything_as_it_was() {
        let mut tensors = vec![Array::from_f32(1.0)];
        let mut optimizer = Optimizer::new(&tensors, 0.1, 10).unwrap();
        for damaged in [f32::NAN, f32::INFINITY] {
            let gradients = [Array::from_f32(damaged)];
            assert!(optimizer.step(&mut tensors, &gradients).is_err());
            assert_eq!((optimizer.taken, tensors[0].item_exact::<f32>()), (0, 1.0));
        }
    }

    #[test]
    fn the_rate_rises_and_falls_to_its_floor() {
        assert!((schedule(0, 1000) - 0.02).abs() < 1e-6);
        assert_eq!(schedule(49, 1000), 1.0);
        assert!((schedule(999, 1000) - FLOOR).abs() < 1e-4);
        assert_eq!(schedule(0, 1), 1.0);
    }

    /// The first step of AdamW moves every value by the rate, whatever the gradient's size.
    #[test]
    fn the_first_step_follows_the_sign_of_the_gradient() {
        let mut tensors = [Array::from_slice(&[1.0_f32, -2.0], &[2])];
        let gradients = [Array::from_slice(&[300.0_f32, -0.5], &[2])];
        let mut optimizer = Optimizer::new(&tensors, 0.1, 1).unwrap();
        optimizer.step(&mut tensors, &gradients).unwrap();
        let values = tensors[0].as_slice::<f32>();
        assert!((values[0] - 0.899).abs() < 1e-4, "{values:?}");
        assert!((values[1] + 1.898).abs() < 1e-3, "{values:?}");
    }

    #[test]
    fn a_saved_state_goes_on_as_if_nothing_had_happened() {
        let start = || [Array::from_slice(&[1.0_f32, -2.0], &[2])];
        let mut tensors = start();
        let mut optimizer = Optimizer::new(&tensors, 0.1, 10).unwrap();
        let gradients = tensors.clone();
        optimizer.step(&mut tensors, &gradients).unwrap();
        let name = format!("flash-optimizer-{}.safetensors", std::process::id());
        let file = std::env::temp_dir().join(name);
        optimizer.save(&file).unwrap();
        let mut restored = Optimizer::new(&start(), 0.1, 10).unwrap();
        restored.restore(&file, 1).unwrap();
        assert_eq!(restored.taken, optimizer.taken);
        for kind in [
            |x: &Optimizer| x.means[0].clone(),
            |x: &Optimizer| x.powers[0].clone(),
        ] {
            let (left, right) = (kind(&restored), kind(&optimizer));
            assert_eq!(left.as_slice::<f32>(), right.as_slice::<f32>());
        }
        std::fs::remove_file(file).unwrap();
    }

    /// Minimizing the distance to a target ends near it.
    #[test]
    fn repeated_steps_find_a_minimum() {
        let target = Array::from_slice(&[0.5_f32, -0.25], &[2]);
        let mut tensors = [Array::zeros::<f32>(&[2]).unwrap()];
        let mut optimizer = Optimizer::new(&tensors, 0.05, 300).unwrap();
        for _ in 0..300 {
            let gradient = &tensors[0] - &target;
            optimizer.step(&mut tensors, &[gradient]).unwrap();
        }
        let error = (&tensors[0] - &target).abs().unwrap().max(None).unwrap();
        assert!(error.item_exact::<f32>() < 0.01);
    }
}
