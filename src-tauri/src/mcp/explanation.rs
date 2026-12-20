//! The desktop interface translates error codes itself; an agent has to understand the text.
use crate::{error::Error, flash::consent};

/// The text an agent reads for an error.
pub(super) fn explanation(error: &Error) -> String {
    let text = error.to_string();
    match text.as_str() {
        consent::REQUIRED => consent::REMOTE_HINT,
        "flash_quality_unavailable" => "Only finished ACE Music v1 Flash songs can be rendered in another quality, and only with the steps of their sampler. Drafts and songs that continue another one cannot.",
        "flash_quality_exists" => "This quality already exists or is being rendered. get_song lists it in renditions.",
        "flash_quality_missing" => "The song has no finished rendition with these steps. get_song lists them in renditions.",
        "master_running" => "The active quality is being mastered right now. Wait for it or cancel it first.",
        "stem_engine_missing" => "The stem separation engine is not installed. If the user agrees to the download, use set_stem_model with download_missing=true. master_song works without it when tracks=false.",
        "stem_model_missing" => "The stem separation model is not installed or not active. list_stem_models shows its state and set_stem_model sets it up. master_song works without it when tracks=false.",
        other => other,
    }
    .into()
}
