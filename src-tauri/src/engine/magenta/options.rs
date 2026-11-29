//! Sampling and style controls for the pinned Magenta RealTime 2 MLX recorder.
use crate::error::{message, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Pinned `MLXEngine` default. The recorder only forwards an override when set.
pub const DEFAULT_TEMPERATURE: f64 = 1.0;
/// Pinned `MLXEngine` default. Vocab size is 1024 RVQ codes.
pub const DEFAULT_TOP_K: i32 = 100;
/// Pinned MusicCoCa classifier-free guidance. MIDI CFG stays at the engine default.
pub const DEFAULT_CFG_MUSICCOCA: f64 = 3.0;

const MAX_TEMPERATURE: f64 = 5.0;
const MAX_TOP_K: i32 = 1024;
const MAX_CFG_MUSICCOCA: f64 = 20.0;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct MagentaOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_k: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cfg_musiccoca: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drumless: Option<bool>,
}

impl MagentaOptions {
    pub(crate) fn from_params(params: &Value) -> Result<Self> {
        match params.get("magenta") {
            None | Some(Value::Null) => Ok(Self::default()),
            Some(value) => {
                let options: Self = serde_json::from_value(value.clone())
                    .map_err(|_| message("magenta_invalid_options"))?;
                options.validate()?;
                Ok(options)
            }
        }
    }

    pub(crate) fn validate(&self) -> Result<()> {
        if self
            .temperature
            .is_some_and(|n| !n.is_finite() || !(0.0..=MAX_TEMPERATURE).contains(&n))
            || self.top_k.is_some_and(|n| !(1..=MAX_TOP_K).contains(&n))
            || self
                .cfg_musiccoca
                .is_some_and(|n| !n.is_finite() || !(0.0..=MAX_CFG_MUSICCOCA).contains(&n))
        {
            return Err(message("magenta_invalid_options"));
        }
        Ok(())
    }

    pub(crate) fn store_effective(params: &mut Value) -> Result<()> {
        let mut options = Self::from_params(params)?;
        options.temperature.get_or_insert(DEFAULT_TEMPERATURE);
        options.top_k.get_or_insert(DEFAULT_TOP_K);
        options.cfg_musiccoca.get_or_insert(DEFAULT_CFG_MUSICCOCA);
        options.drumless.get_or_insert(false);
        params["magenta"] = serde_json::to_value(options)?;
        Ok(())
    }

    pub(crate) fn append_arguments(&self, arguments: &mut Vec<String>) {
        if let Some(temperature) = self.temperature {
            arguments.extend(["--temperature".into(), temperature.to_string()]);
        }
        if let Some(top_k) = self.top_k {
            arguments.extend(["--top-k".into(), top_k.to_string()]);
        }
        if let Some(cfg_musiccoca) = self.cfg_musiccoca {
            arguments.extend(["--cfg-musiccoca".into(), cfg_musiccoca.to_string()]);
        }
        if self.drumless == Some(true) {
            arguments.push("--drumless".into());
        }
    }
}
