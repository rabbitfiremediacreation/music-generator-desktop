//! The desktop interface translates error codes itself; an agent has to understand the text.
use crate::{error::Error, flash::consent};

/// The text an agent reads for an error.
pub(super) fn explanation(error: &Error) -> String {
    let text = error.to_string();
    match text.as_str() {
        consent::REQUIRED => consent::REMOTE_HINT,
        "flash_windows_on_hold" => "ACE Music v1 Flash is withheld on Windows for now, because Windows Security flags the publisher's service. This is being clarified in issue #502. Existing Flash songs stay playable and exportable, but Flash cannot be installed or generate anything on this computer.",
        "flash_platform_unsupported" => "ACE Music v1 Flash has no supported runtime on this computer. It needs a Mac with Apple silicon, or Linux x86_64 with a suitable NVIDIA graphics card.",
        "flash_quality_unavailable" => "Only finished ACE Music v1 Flash songs can be rendered in another quality, and only with the steps of their sampler. Drafts and songs that continue another one cannot.",
        "flash_quality_exists" => "This quality already exists or is being rendered. get_song lists it in renditions.",
        "flash_quality_missing" => "The song has no finished rendition with these steps. get_song lists them in renditions.",
        "master_running" => "This quality is being mastered right now. Wait for it or cancel it first.",
        "stem_engine_missing" => "The stem separation engine is not installed. If the user agrees to the download, use set_stem_model with download_missing=true. master_song works without it when tracks=false.",
        "stem_model_missing" => "The stem separation model is not installed or not active. list_stem_models shows its state and set_stem_model sets it up. master_song works without it when tracks=false.",
        other => other,
    }
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::message;

    #[test]
    fn agents_read_why_flash_is_not_offered_here() {
        let withheld = explanation(&message("flash_windows_on_hold"));
        assert!(withheld.contains("Windows Security") && withheld.contains("#502"));
        let unsupported = explanation(&message("flash_platform_unsupported"));
        assert!(unsupported.contains("Apple silicon") && !unsupported.contains("Windows"));
    }
}
