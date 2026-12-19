//! Optional local engine "ACE Music v1 Flash": consent, isolated runtime, owned service, adapter.
//! The service is the publisher's Python program or the app's own engine plug-in.
mod adapter;
mod api;
pub(crate) mod commands;
pub(crate) mod consent;
mod environment;
#[cfg(test)]
mod gates;
mod generation;
#[cfg(test)]
mod guidance;
#[cfg(all(test, unix))]
mod hardware;
mod jobs;
mod layout;
mod live;
mod options;
pub(crate) mod package;
mod plan_caption;
mod release;
mod retake;
pub(crate) mod runtime;
mod sampler;
mod sampling;
pub(crate) mod score;
mod service;
mod system;

use crate::{
    catalog::Selection,
    error::{message, Result},
};
pub(crate) use generation::{finished, generate};
pub(crate) use layout::Layout;
pub(crate) use options::validate_text;
pub use options::FlashOptions;
pub(crate) use retake::ensure_source;
pub(crate) use sampler::Sampler;

pub(crate) const PROVIDER: &str = "ace-music-flash";

/// The app's own engine in place of the publisher's service.
pub(crate) struct NativeEngine<'a> {
    pub program: &'a std::path::Path,
    /// The version its catalog entry names.
    pub version: &'a str,
}

/// The running service and the song it currently plays, shared by the worker and the interface.
#[derive(Default)]
pub(crate) struct Flash {
    pub service: service::Service,
    pub live: live::Live,
}

impl Flash {
    /// Free the model memory. Finished songs do not depend on the service.
    pub fn stop(&self) {
        self.live.clear();
        self.service.stop();
    }

    /// Free the model memory if the running service was started from `folder`.
    pub fn stop_from(&self, folder: &std::path::Path) {
        if self.service.stop_from(folder) {
            self.live.clear();
        }
    }
}

/// The written permission covers generation on this device only. The phone page is served to the
/// local network and MCP is a generation interface, so neither may start this engine.
pub(crate) fn ensure_local_only(selection: &Selection) -> Result<()> {
    if selection.provider == PROVIDER {
        return Err(message("flash_remote_unavailable"));
    }
    Ok(())
}
