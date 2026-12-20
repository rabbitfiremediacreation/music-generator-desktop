//! How the model draws its words, notes and sounds, with the limits of the official service.
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

const TEMPERATURE: RangeInclusive<f64> = 0.05..=2.0;
const TOP_K: RangeInclusive<u32> = 1..=1000;
const TOP_P: RangeInclusive<f64> = 0.01..=1.0;
const PENALTY: RangeInclusive<f64> = 1.0..=2.0;
const WINDOW: RangeInclusive<u32> = 0..=100;

/// Changed values of one writing stage. Missing ones keep the service's own defaults.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct StageSampling {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = *TEMPERATURE.start(), max = *TEMPERATURE.end()))]
    pub temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = *TOP_K.start(), max = *TOP_K.end()))]
    pub top_k: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = *TOP_P.start(), max = *TOP_P.end()))]
    pub top_p: Option<f64>,
    /// Pushes repeated tokens back. It counts the last `window` tokens.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = *PENALTY.start(), max = *PENALTY.end()))]
    pub penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = *WINDOW.start(), max = *WINDOW.end()))]
    pub window: Option<u32>,
}

impl StageSampling {
    fn is_valid(&self) -> bool {
        within(self.temperature, TEMPERATURE)
            && within(self.top_k, TOP_K)
            && within(self.top_p, TOP_P)
            && within(self.penalty, PENALTY)
            && within(self.window, WINDOW)
    }
}

/// The three stages the language model writes: song plan, ABC score and music.
#[derive(Clone, Copy, Debug, Default, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Sampling {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plan: Option<StageSampling>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abc: Option<StageSampling>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub music: Option<StageSampling>,
}

impl Sampling {
    pub(super) fn is_valid(&self) -> bool {
        [self.plan, self.abc, self.music]
            .iter()
            .flatten()
            .all(StageSampling::is_valid)
    }
}

fn within<T: PartialOrd>(value: Option<T>, range: RangeInclusive<T>) -> bool {
    value.is_none_or(|value| range.contains(&value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn every_value_has_the_limits_of_the_service() {
        let is_valid = |name: &str, value: serde_json::Value| {
            let stage = json!({ name: value });
            ["plan", "abc", "music"].map(|part| {
                let sampling: Sampling = serde_json::from_value(json!({ part: stage })).unwrap();
                sampling.is_valid()
            })
        };
        for (name, inside, outside) in [
            ("temperature", [0.05, 2.0], [0.04, 2.01]),
            ("top_p", [0.01, 1.0], [0.0, 1.01]),
            ("penalty", [1.0, 2.0], [0.99, 2.01]),
        ] {
            assert!(inside.iter().all(|n| is_valid(name, json!(n)) == [true; 3]));
            assert!(outside
                .iter()
                .all(|n| is_valid(name, json!(n)) == [false; 3]));
        }
        for (name, inside, outside) in [
            ("top_k", [1, 1000], [0, 1001]),
            ("window", [0, 100], [101, 900]),
        ] {
            assert!(inside.iter().all(|n| is_valid(name, json!(n)) == [true; 3]));
            assert!(outside
                .iter()
                .all(|n| is_valid(name, json!(n)) == [false; 3]));
        }
    }

    #[test]
    fn unknown_stages_values_and_fractions_are_refused() {
        for value in [
            json!({"score": {"top_k": 5}}),
            json!({"plan": {"min_p": 0.1}}),
            json!({"plan": {"top_k": 5.5}}),
        ] {
            assert!(serde_json::from_value::<Sampling>(value).is_err());
        }
    }
}
