//! Finds VST 3 effects, sends audio files through them and opens their windows. The effects never
//! run in the process of the app. Other systems than macOS have no host yet, every job fails there.

mod failure;
mod jobs;
mod messages;
mod service;
mod window;
mod worker;

pub use failure::Failure;
pub use jobs::{check, render, scan, Check, Found, Render, Scan};
pub use messages::{Broken, Effect, PluginId, Problem, State, Timing};
pub use window::{edit, Change, Edit};
