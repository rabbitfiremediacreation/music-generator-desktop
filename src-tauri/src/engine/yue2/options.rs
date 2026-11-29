use crate::error::{message, Result};
use serde::{Deserialize, Serialize};

pub const PINNED_REVISION: &str = "e646d5228911ae1b81ac2a261115a255848ce85f";
pub const PINNED_GGML_REVISION: &str = "ef4555b7aede4467a5de803b103615e0a5f30dd8";
pub const PRECISIONS: &[&str] = &["Q8_0", "Q6_K", "Q5_K_M", "BF16"];
pub const DEFAULT_FLOW_STEPS: u32 = 32;
pub const ENGINE_DEFAULT_PEAK_CLIP: u32 = 10;
pub const APP_DEFAULT_PEAK_CLIP: u32 = 0;
pub const ENGINE_DEFAULT_CFG_SCALE: f64 = -1.0;
const MAX_TOKENS: u32 = 32_768;
const MAX_SCORE_BYTES: usize = 16 * 1024;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Planning {
    Full,
    Melody,
    Off,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Yue2Options {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lm_seed: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub steps: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cot: Option<Planning>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cfg_scale: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub peak_clip: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abc: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub abc_sampling: Option<Sampling>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub semantic_sampling: Option<Sampling>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Sampling {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_p: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repetition_penalty: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub penalty_window: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub min_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
}

impl Sampling {
    fn validate(&self, stage: &str, default_min: u32, default_max: u32) -> Result<()> {
        let maximum = self.max_tokens.unwrap_or(default_max);
        if self.temperature.is_some_and(|n| !(0.0..=5.0).contains(&n))
            || self.top_p.is_some_and(|n| !((n as f32) > 0.0 && n <= 1.0))
            || self.top_k.is_some_and(|n| n < 1)
            || self
                .repetition_penalty
                .is_some_and(|n| !(n as f32).is_finite() || n as f32 <= 0.0)
            || self.penalty_window.is_some_and(|n| !(1..=100).contains(&n))
            || !(1..=MAX_TOKENS).contains(&maximum)
            || self.min_tokens.unwrap_or(default_min) > maximum
        {
            return Err(message(format!("yue2_invalid_{stage}_sampling")));
        }
        Ok(())
    }
}

impl Yue2Options {
    pub(crate) fn has_score(&self) -> bool {
        self.abc
            .as_deref()
            .is_some_and(|abc| !abc.trim().is_empty())
    }

    pub(crate) fn needs_instrumental_planning(&self, instrumental: bool) -> bool {
        instrumental && !self.has_score()
    }

    /// Fill values historical jobs received when `yue2` was omitted.
    ///
    /// The pinned CLI treats omit as its own defaults (`steps` 32, `peak_clip` 10).
    /// Desktop generations have always sent true-peak normalization, so omitted
    /// `peak_clip` stays 0 rather than the engine's percentile 10.
    pub(crate) fn apply_legacy_defaults(&mut self) {
        self.steps.get_or_insert(DEFAULT_FLOW_STEPS);
        self.peak_clip.get_or_insert(APP_DEFAULT_PEAK_CLIP);
    }

    pub(crate) fn validate(&self, instrumental: bool) -> Result<()> {
        let has_score = self.has_score();
        if self
            .lm_seed
            .is_some_and(|n| !(-1..=i64::from(u32::MAX)).contains(&n))
            || self
                .steps
                .is_some_and(|n| !(1..=crate::generation_limits::MAX_INFERENCE_STEPS).contains(&n))
            || self
                .cfg_scale
                .is_some_and(|n| n != ENGINE_DEFAULT_CFG_SCALE && !(0.0..=10.0).contains(&n))
            || self.peak_clip.is_some_and(|n| n > 999)
        {
            return Err(message("yue2_invalid_options"));
        }
        if self
            .abc
            .as_deref()
            .is_some_and(|abc| abc.len() > MAX_SCORE_BYTES || abc.contains('\0'))
        {
            return Err(message("yue2_invalid_score"));
        }
        if self.cot == Some(Planning::Off) && (instrumental || has_score) {
            return Err(message("yue2_score_requires_planning"));
        }
        if instrumental
            && has_score
            && super::score::instrumental_score(self.abc.as_deref().unwrap_or_default()).is_none()
        {
            return Err(message("yue2_invalid_instrumental_score"));
        }
        if let Some(sampling) = &self.abc_sampling {
            sampling.validate("abc", 32, 4096)?;
        }
        if let Some(sampling) = &self.semantic_sampling {
            sampling.validate("semantic", 200, 9000)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinned_controls_are_identical_across_quantizations() {
        assert_eq!(PINNED_REVISION, "e646d5228911ae1b81ac2a261115a255848ce85f");
        assert_eq!(
            PINNED_GGML_REVISION,
            "ef4555b7aede4467a5de803b103615e0a5f30dd8"
        );
        assert_eq!(PRECISIONS, ["Q8_0", "Q6_K", "Q5_K_M", "BF16"]);
        assert_eq!(DEFAULT_FLOW_STEPS, 32);
        assert_eq!(ENGINE_DEFAULT_PEAK_CLIP, 10);
        assert_eq!(APP_DEFAULT_PEAK_CLIP, 0);
        assert_eq!(ENGINE_DEFAULT_CFG_SCALE, -1.0);
    }

    #[test]
    fn omitted_options_keep_legacy_peak_normalization() {
        let mut options = Yue2Options::default();
        options.apply_legacy_defaults();
        assert_eq!(options.steps, Some(DEFAULT_FLOW_STEPS));
        assert_eq!(options.peak_clip, Some(APP_DEFAULT_PEAK_CLIP));
        assert_ne!(options.peak_clip, Some(ENGINE_DEFAULT_PEAK_CLIP));
        assert!(options.cot.is_none());
        assert!(options.cfg_scale.is_none());
        assert!(options.abc_sampling.is_none());
        assert!(options.semantic_sampling.is_none());
        options.validate(false).unwrap();
        options.validate(true).unwrap();
    }

    #[test]
    fn score_reuse_requires_planning_and_skips_the_instrumental_planner() {
        let mut options = Yue2Options {
            abc: Some("X:1\nCDEF|".into()),
            cot: Some(Planning::Melody),
            ..Default::default()
        };
        options.validate(false).unwrap();
        assert!(!options.needs_instrumental_planning(false));
        assert!(!options.needs_instrumental_planning(true));
        options.cot = Some(Planning::Off);
        assert!(options.validate(false).is_err());
        options.abc = None;
        assert!(options.needs_instrumental_planning(true));
        assert!(!options.needs_instrumental_planning(false));
    }
}
