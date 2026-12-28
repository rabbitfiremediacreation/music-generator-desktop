//! The desktop interface translates error codes itself; an agent has to understand the text.
use crate::{
    error::Error,
    flash::{consent, MAX_TEXT_CHARACTERS},
};

/// The text an agent reads for an error.
pub(super) fn explanation(error: &Error) -> String {
    let text = error.to_string();
    match text.as_str() {
        consent::REQUIRED => consent::REMOTE_HINT,
        "flash_windows_on_hold" => "ACE Music v1 Flash is withheld on Windows for now, because Windows Security flags the publisher's service. This is being clarified in issue #502. Existing Flash songs stay playable and exportable, but Flash cannot be installed or generate anything on this computer.",
        "flash_platform_unsupported" => "ACE Music v1 Flash has no supported runtime on this computer. It needs a Mac with Apple silicon, or Linux x86_64 with a suitable NVIDIA graphics card.",
        "flash_text_too_long" => return flash_text_too_long(),
        "flash_quality_unavailable" => "Only finished ACE Music v1 Flash songs can be rendered in another quality, and only with the steps of their sampler. Drafts and songs that continue another one cannot.",
        "flash_quality_unverifiable" => "The intermediate results of this song are gone, so nobody can tell whether another quality would still be the same music. The song stays as it is.",
        "flash_engine_outdated" => "This needs the current version of the Native MLX engine. The user can update it in the desktop app under Settings > Engines.",
        "flash_quality_exists" => "This quality already exists or is being rendered. get_song lists it in renditions.",
        "flash_quality_missing" => "The song has no finished rendition with these steps. get_song lists them in renditions.",
        "master_running" => "This quality is being mastered right now. Wait for it or cancel it first.",
        "master_curve_unknown" => "There is no own curve with this id. list_master_curves shows them.",
        "master_curve_style" => "Pass either style or curve, not both.",
        "master_curve_name" => "The name of a curve needs 1 to 60 characters on one line.",
        "master_curve_name_taken" => "Another curve already has this name. list_master_curves shows them.",
        "master_curve_songs" => "A curve needs 1 to 20 songs.",
        "master_curve_length" => "One of the songs is longer than 30 minutes.",
        "master_curve_disjoint" => "The songs have too few frequency ranges in common for one curve.",
        "master_curve_silent" => "One of the songs is silent or too short to measure.",
        "stem_native_standard_only" | "stem_native_engine_hint" => "audio_cpp supports standard HTDemucs settings only. Omit inference overrides, or select pytorch if list_stem_models reports pytorch_available.",
        "stem_engine_missing" => "The stem separation engine is not installed. If the user agrees to the download, use set_stem_model with download_missing=true. master_song works without it when tracks=false.",
        "stem_model_missing" => "The stem separation model is not installed or not active. list_stem_models shows its state and set_stem_model sets it up. master_song works without it when tracks=false.",
        "debug_tools_disabled" => "The debug tools are off. Only the user can turn them on, in the desktop app under Settings > Labs. To report a problem without them, the user can copy a template under Settings > Report a problem.",
        "debug_log_unknown" => "There is no log with this name. get_debug_report lists them in logs.",
        other => other,
    }
    .into()
}

fn flash_text_too_long() -> String {
    format!("The texts are too long for ACE Music v1 Flash. Description, style and lyrics together may have up to {MAX_TEXT_CHARACTERS} characters. With flash.plan_caption_prompt, flash.plan_caption and lyrics together have the same limit. An extension keeps the descriptions of its original song, so they count even if the request leaves them out.")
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

    #[test]
    fn agents_read_how_long_flash_texts_may_be() {
        let refused = explanation(&message("flash_text_too_long"));
        assert!(refused.contains("4061 characters") && refused.contains("flash.plan_caption"));
    }
}
