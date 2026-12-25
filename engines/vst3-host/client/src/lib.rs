//! Finds VST 3 effects, sends audio files through them and opens their windows. The effects never
//! run in the process of the app.

mod failure;
mod jobs;
mod messages;
#[cfg(target_os = "macos")]
mod service;
mod worker;

pub use failure::Failure;
pub use jobs::{edit, render, scan, Edit, Found, Render, Scan};
pub use messages::{Broken, Effect, PluginId, Problem, State};
