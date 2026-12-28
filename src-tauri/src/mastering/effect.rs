//! At most one VST 3 effect in a master, between the shaping and the loudness. It runs in a
//! process of its own, see `engines/vst3-host`. `stems/effect.rs` uses the same way for tracks.
pub(crate) mod commands;
mod found;
mod host;
pub(crate) mod live;
mod window;

#[cfg(test)]
pub(crate) mod tests;

use super::Options;
pub(crate) use commands::run;
pub(crate) use host::{ensure_usable, render, Insert};
use serde::{Deserialize, Serialize};
use vst3_host_client::{PluginId, State};
pub(crate) use window::show;

/// An effect with the settings a person gave it in its window.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub(crate) struct Effect {
    #[serde(flatten)]
    pub id: PluginId,
    pub name: String,
    pub vendor: String,
    /// Missing as long as the effect has the settings it starts with.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<State>,
}

/// Everything a master is made with. Agents only ever give `Options`, so they cannot choose an
/// effect, which would run foreign code.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub(crate) struct Recipe {
    #[serde(flatten)]
    pub options: Options,
    /// Missing in masters from before effects.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect: Option<Effect>,
}

impl From<Options> for Recipe {
    fn from(options: Options) -> Self {
        Self {
            options,
            effect: None,
        }
    }
}
