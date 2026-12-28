//! Optional local engine "ACE Music v1 Flash": consent, isolated runtime, owned service, adapter.
//! The service is the publisher's Python program or the app's own engine plug-in.
mod adapter;
mod api;
pub(crate) mod commands;
pub(crate) mod consent;
mod environment;
#[cfg(test)]
pub(crate) mod gates;
mod generation;
#[cfg(test)]
mod guidance;
#[cfg(all(test, unix))]
mod hardware;
mod jobs;
mod layout;
mod live;
mod music;
mod options;
pub(crate) mod package;
mod plan_caption;
mod precision;
mod release;
mod retake;
pub(crate) mod runtime;
mod sampler;
mod sampling;
pub(crate) mod score;
mod service;
mod short_folder;

pub(crate) use generation::{finished, generate, RERENDERED};
pub(crate) use layout::Layout;
pub(crate) use music::original;
pub use options::FlashOptions;
pub(crate) use options::{plan_text_budget, text_budget, validate_text, MAX_TEXT_CHARACTERS};
pub use precision::DitPrecision;
pub(crate) use precision::KEY as DIT_PRECISION;
pub(crate) use release::MODEL_FOLDER;
pub(crate) use retake::ensure_source;
pub(crate) use sampler::{Sampler, MAX_STEPS};

pub(crate) const PROVIDER: &str = "ace-music-flash";

/// The app's own engine in place of the publisher's service.
pub(crate) struct NativeEngine<'a> {
    pub program: &'a std::path::Path,
    /// The version its catalog entry names.
    pub version: &'a str,
    /// Keep only the models in memory that are computing.
    pub low_vram: bool,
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
