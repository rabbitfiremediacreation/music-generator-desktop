//! The methods that turn the written music into sound, and the steps each quality level takes.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// The service also knows `euler16` and `euler50`. They are `euler` with another default step
/// count, and the app always states the steps.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, JsonSchema, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Sampler {
    /// Computes the model twice per step.
    #[default]
    Midpoint,
    /// Computes the model once per step.
    Euler,
    /// Computes the model once per step and once more in the first one.
    Ab3,
}

pub(crate) const MAX_STEPS: u32 = 100;

impl Sampler {
    /// How many steps of the default method take as much computing as `steps` of this one.
    pub(crate) fn cost(self, steps: u32) -> f64 {
        match self {
            Self::Midpoint => f64::from(steps),
            Self::Euler => f64::from(steps) / 2.0,
            Self::Ab3 => f64::from(steps + 1) / 2.0,
        }
    }

    /// The steps that take as much computing as `steps` of the default method.
    pub(crate) fn equivalent(self, steps: u32) -> u32 {
        match self {
            Self::Midpoint => steps,
            Self::Euler => (2 * steps).min(MAX_STEPS),
            Self::Ab3 => (2 * steps - 1).min(MAX_STEPS),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_level_computes_the_model_equally_often_with_every_method() {
        for steps in [8, 16, 24, 32] {
            assert_eq!(Sampler::Midpoint.equivalent(steps) * 2, 2 * steps);
            for method in [Sampler::Midpoint, Sampler::Euler, Sampler::Ab3] {
                assert_eq!(method.cost(method.equivalent(steps)), f64::from(steps));
            }
            assert_eq!(Sampler::Euler.equivalent(steps), 2 * steps);
            assert_eq!(Sampler::Ab3.equivalent(steps) + 1, 2 * steps);
        }
        assert_eq!(Sampler::Euler.equivalent(100), MAX_STEPS);
        assert_eq!(Sampler::Ab3.equivalent(100), MAX_STEPS);
    }
}
