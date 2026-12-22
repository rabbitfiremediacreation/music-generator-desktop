//! What requests of all Labs engines have in common.
use crate::{flash::FlashOptions, types::GenerateRequest};
use unicode_normalization::UnicodeNormalization;

/// Labs engines take tempo, key, meter and language. Everything else a request can ask for is beyond them:
/// scores, covers, LoRAs, retakes, extensions and several versions at once.
pub(super) fn is_supported(request: &GenerateRequest, options: &FlashOptions) -> bool {
    let supported = FlashOptions {
        bpm: options.bpm,
        keyscale: options.keyscale.clone(),
        timesignature: options.timesignature.clone(),
        language: options.language.clone(),
        ..Default::default()
    };
    request.variants == 1
        && request.lora.is_none()
        && request.remix.is_none()
        && request.reference_audio.is_none()
        && *options == supported
}

/// The engines tokenize letters as they come, so a decomposed umlaut would become other tokens.
pub(super) fn composed(text: &str) -> String {
    text.nfc().collect()
}
