//! What requests of all Labs engines have in common.
use crate::{
    flash::{validate_text, FlashOptions},
    generation_limits::exceeds_native_text,
    types::GenerateRequest,
};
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

/// Description and lyrics as the engines read them. Instrumental music has no lyrics.
pub(super) fn texts(request: &GenerateRequest, caption: &str) -> (String, String) {
    let lyrics = match request.instrumental {
        true => String::new(),
        false => composed(request.lyrics.trim()),
    };
    (composed(caption), lyrics)
}

/// Whether the queue would refuse the texts for any Flash model. It counts them as typed, so this can happen
/// to texts an engine has room for. The engines refuse them first, because only they can name their own limit.
pub(super) fn exceeds_shared_limits(request: &GenerateRequest, caption: &str) -> bool {
    exceeds_native_text(request, caption) || validate_text(request, caption).is_err()
}

/// The engines tokenize letters as they come, so a decomposed umlaut would become other tokens.
fn composed(text: &str) -> String {
    text.nfc().collect()
}
