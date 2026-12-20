//! The methods that walk from noise to music, as in the official `acemusic/solver.py`.

use anyhow::Result;
use mlx_rs::Array;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Method {
    /// Computes the model twice per step.
    #[default]
    Midpoint,
    /// Computes the model once per step.
    Euler,
    /// `Euler` under the names that state its steps.
    Euler16,
    Euler50,
    /// Computes the model once per step and once more in the first one. Later steps also use
    /// what the two steps before them found.
    Ab3,
}

impl Method {
    pub fn default_steps(self) -> u32 {
        match self {
            Self::Ab3 => 15,
            Self::Euler50 => 50,
            _ => 16,
        }
    }
}

/// Where a step asks for the model's direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Point {
    Start,
    Middle,
}

/// Go from `noise` at time 1 to the result at time 0 in equal steps. `velocity` computes the
/// direction at a state and time; `progress` is called after each step and ends the walk with
/// an error.
pub fn solve(
    method: Method,
    noise: Array,
    steps: u32,
    mut velocity: impl FnMut(&Array, f32, Point) -> Result<Array>,
    mut progress: impl FnMut(u32) -> Result<()>,
) -> Result<Array> {
    let time = |step: u32| 1.0 - step as f32 / steps as f32;
    let mut state = noise;
    let mut history: Vec<(f32, Array)> = Vec::new();
    for step in 0..steps {
        let (start, end) = (time(step), time(step + 1));
        let width = start - end;
        let first = velocity(&state, start, Point::Start)?;
        if method == Method::Ab3 {
            history.insert(0, (start, first.clone()));
            history.truncate(3);
        }
        let direction = match method {
            Method::Ab3 if step > 0 => extrapolated(&history, start, end)?,
            Method::Ab3 | Method::Midpoint => {
                let middle = &state - first * Array::from_f32(width / 2.0);
                middle.eval()?;
                velocity(&middle, start - width / 2.0, Point::Middle)?
            }
            Method::Euler | Method::Euler16 | Method::Euler50 => first,
        };
        state -= direction * Array::from_f32(width);
        state.eval()?;
        progress(step + 1)?;
    }
    Ok(state)
}

/// The mean direction from `start` to `end` on the curve through the known directions.
fn extrapolated(history: &[(f32, Array)], start: f32, end: f32) -> Result<Array> {
    let nodes: Vec<f64> = history.iter().map(|(time, _)| f64::from(*time)).collect();
    let weights = weights(&nodes, f64::from(start), f64::from(end));
    let parts = weights.iter().zip(history);
    let sum = parts
        .map(|(weight, (_, value))| value * Array::from_f32(*weight as f32))
        .reduce(|sum, part| sum + part);
    sum.ok_or_else(|| anyhow::anyhow!("A step needs an earlier direction"))
}

/// Integrate the Lagrange polynomials through `nodes` with two Gauss points.
fn weights(nodes: &[f64], start: f64, end: f64) -> Vec<f64> {
    let (middle, half) = ((start + end) / 2.0, (start - end) / 2.0);
    let points = [-1.0, 1.0].map(|side: f64| middle + side * half / 3_f64.sqrt());
    let basis = |index: usize, point: f64| -> f64 {
        let others = nodes
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != index);
        others
            .map(|(_, other)| (point - other) / (nodes[index] - other))
            .product()
    };
    (0..nodes.len())
        .map(|index| points.iter().map(|point| basis(index, *point)).sum::<f64>() / 2.0)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Solve `dx/dt = x cos(3t)` from 1 to 0 and count how often the direction was asked for.
    fn wave(method: Method, steps: u32) -> (f32, usize) {
        let mut calls = 0;
        let velocity = |state: &Array, time: f32, _: Point| {
            calls += 1;
            Ok(state * Array::from_f32((3.0 * time).cos()))
        };
        let result = solve(method, Array::from_f32(1.0), steps, velocity, |_| Ok(())).unwrap();
        (result.item_exact::<f32>(), calls)
    }

    #[test]
    fn each_method_computes_the_model_as_often_as_the_official_one() {
        assert_eq!(wave(Method::Midpoint, 16).1, 32);
        assert_eq!(wave(Method::Euler, 16).1, 16);
        assert_eq!(wave(Method::Ab3, 15).1, 16);
        assert_eq!(wave(Method::Ab3, 1).1, 2);
    }

    #[test]
    fn a_walk_ends_after_the_step_that_is_refused() {
        let mut calls = 0;
        let velocity = |state: &Array, _: f32, _: Point| {
            calls += 1;
            Ok(state.clone())
        };
        let result = solve(Method::Euler, Array::from_f32(1.0), 100, velocity, |step| {
            anyhow::ensure!(step < 3, "enough");
            Ok(())
        });
        assert_eq!(result.unwrap_err().to_string(), "enough");
        assert_eq!(calls, 3);
    }

    /// The expected values come from the official `acemusic/solver.py`.
    #[test]
    fn each_method_arrives_where_the_official_one_does() {
        for (method, expected) in [
            (Method::Midpoint, 0.953129),
            (Method::Euler, 1.049529),
            (Method::Euler50, 1.049529),
            (Method::Ab3, 0.949961),
        ] {
            assert!((wave(method, 8).0 - expected).abs() < 1e-5, "{method:?}");
        }
    }

    #[test]
    fn equal_steps_have_the_classic_weights() {
        let close = |actual: Vec<f64>, expected: &[f64]| {
            assert_eq!(actual.len(), expected.len());
            assert!(actual
                .iter()
                .zip(expected)
                .all(|(a, b)| (a - b).abs() < 1e-9));
        };
        close(weights(&[0.5, 0.75], 0.5, 0.25), &[1.5, -0.5]);
        let third = [23.0 / 12.0, -16.0 / 12.0, 5.0 / 12.0];
        close(weights(&[0.5, 0.75, 1.0], 0.5, 0.25), &third);
    }
}
