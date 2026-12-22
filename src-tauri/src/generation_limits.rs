use crate::{
    catalog::{FloatRange, GenerationCapabilities, IntegerRange},
    error::{message, Result},
    model_conditioning,
    text_budget::TextBudget,
    types::GenerateRequest,
};

/// The verified desktop runtime supports up to two hundred diffusion iterations.
pub const MAX_INFERENCE_STEPS: u32 = 200;
pub const RANDOM_SEED_VARIANT_LIMIT: u32 = 10;
pub(crate) const LEGACY_INFERENCE_STEPS_LIMIT: u32 = 100;
const MAX_NATIVE_TEXT_BYTES: usize = 8 * 1024;
pub(crate) const MAX_EXTENDED_DURATION: u32 = 900;

/// Extend variable-length song profiles by rendering within each engine's duration range.
pub(crate) fn supports_extended_duration(capabilities: &GenerationCapabilities) -> bool {
    capabilities.output_kind.is_audio()
        && capabilities.bars.is_none()
        && !capabilities.reference_audio
        && !capabilities.flash_options
        && capabilities.min_duration < capabilities.max_duration
        && capabilities.max_duration >= 30
}

pub(crate) fn max_duration(capabilities: &GenerationCapabilities, extended: bool) -> u32 {
    if extended && supports_extended_duration(capabilities) {
        MAX_EXTENDED_DURATION
    } else {
        capabilities.max_duration
    }
}

/// Validate the profile-specific request shape and return the duration to store with the job.
pub fn validate_request(
    request: &GenerateRequest,
    capabilities: &GenerationCapabilities,
) -> Result<f64> {
    let selection = request.model_selection.as_ref();
    let provider = selection.map_or("ace-step", |selection| selection.provider.as_str());
    let caption = model_conditioning::caption(request, provider);
    let model_input =
        selection.map(|selection| model_conditioning::runner_input(request, selection, &caption));
    validate_effective_request(
        request,
        capabilities,
        model_input.as_deref().unwrap_or(&caption),
    )
}

pub(crate) fn validate_effective_request(
    request: &GenerateRequest,
    capabilities: &GenerationCapabilities,
    model_input: &str,
) -> Result<f64> {
    if let Some(options) = &request.yue2 {
        if !capabilities.yue2_options {
            return Err(message(
                "This model does not support YuE2 generation options",
            ));
        }
        options.validate(request.instrumental)?;
    }
    if let Some(options) = &request.flash {
        if !capabilities.flash_options {
            return Err(message("flash_options_unsupported"));
        }
        options.validate()?;
        options.validate_prompt(&request.lyrics)?;
    }
    if capabilities.flash_options {
        crate::flash::validate_text(model_input, &request.lyrics)?;
    }
    match (
        capabilities.reference_audio || request.remix.is_some(),
        request.reference_audio.as_deref(),
    ) {
        (true, None) => return Err(message("mulacover_reference_required")),
        (true, Some(id)) if !crate::reference_audio::valid_id(id) => {
            return Err(message("mulacover_reference_invalid"));
        }
        (false, Some(_)) => return Err(message("This model does not support reference audio")),
        _ => {}
    }
    let variant_limit = if request.seed == -1 {
        capabilities.max_variants.max(RANDOM_SEED_VARIANT_LIMIT)
    } else {
        capabilities.max_variants
    };
    if request.variants == 0 || request.variants > variant_limit {
        return Err(message(format!(
            "This model supports 1 to {variant_limit} variants"
        )));
    }
    if let Some(maximum) = capabilities.max_seed {
        let last_seed = request.seed.checked_add(i64::from(request.variants - 1));
        if request.seed != -1
            && (request.seed < 0 || last_seed.is_none_or(|seed| seed > i64::from(maximum)))
        {
            return Err(message(format!(
                "This model supports seeds from 0 to {maximum} or -1 for a random seed"
            )));
        }
    }
    if !capabilities.output_kind.is_audio() {
        if model_input.trim_matches(',').trim().is_empty() {
            return Err(message("Enter a text prompt for MIDI generation"));
        }
        if model_input.len() > MAX_NATIVE_TEXT_BYTES || model_input.contains('\0') {
            return Err(message(
                "The MIDI prompt must be at most 8 KiB and cannot contain NUL characters",
            ));
        }
    }
    let duration = match (&capabilities.bars, request.bars) {
        (Some(choices), Some(bars)) if choices.contains(&bars) => {
            if !(1..=300).contains(&request.bpm) {
                return Err(message("Enter a whole-number BPM from 1 to 300"));
            }
            if model_input.is_empty() {
                return Err(message("Enter a short-clip description"));
            }
            240.0 * f64::from(bars) / f64::from(request.bpm)
        }
        (Some(_), _) => return Err(message("Choose a supported number of bars")),
        (None, Some(_)) => return Err(message("This model does not support bar counts")),
        (None, None) => request.duration,
    };
    let minimum = if capabilities.advanced {
        0
    } else {
        capabilities.min_duration
    };
    let maximum = max_duration(capabilities, request.ignore_recommended_duration);
    if !(f64::from(minimum)..=f64::from(maximum)).contains(&duration) {
        if capabilities.bars.is_some() {
            return Err(message(format!(
                "The selected BPM and bar count exceed this model's {}-second limit",
                capabilities.max_duration
            )));
        }
        return Err(message(format!(
            "This model supports durations between {minimum} and {} seconds",
            maximum
        )));
    }
    if !capabilities.prompt && model_input.is_empty() {
        return Err(message(if capabilities.style_description {
            "Enter a style description for this model"
        } else {
            "Enter at least one style tag"
        }));
    }
    if request.instrumental && !capabilities.instrumental {
        return Err(message(if capabilities.lyrics_required {
            "This model requires a vocal song"
        } else {
            "This model does not support the instrumental control"
        }));
    }
    if capabilities.instrumental && !capabilities.lyrics && !request.instrumental {
        return Err(message("This model generates instrumental music only"));
    }
    if !capabilities.lyrics && !request.lyrics.trim().is_empty() {
        return Err(message("This model does not support lyrics"));
    }
    if capabilities.lyrics_required
        && !request.instrumental
        && (request.lyrics.trim().is_empty()
            || request.lyrics.trim().eq_ignore_ascii_case("[instrumental]"))
    {
        return Err(message("Enter lyrics for this model"));
    }
    if capabilities.cfg_range().is_none() {
        validate_missing_cfg(request.cfg_scale, capabilities.flash_options)?;
    }
    if let Some(range) = capabilities.cfg_range() {
        if let Some(cfg) = request.cfg_scale {
            if !cfg.is_finite() || cfg < range.min || cfg > range.max {
                return Err(message(format!(
                    "This model supports CFG scale from {} to {}",
                    range.min, range.max
                )));
            }
        }
    }
    if let Some(range) = capabilities.step_range() {
        if request.inference_steps != 0
            && !(range.min..=range.max).contains(&request.inference_steps)
        {
            return Err(message(format!(
                "This model supports inference steps from {} to {}",
                range.min, range.max
            )));
        }
    } else if !capabilities.allows_inference_steps() && request.inference_steps != 0 {
        return Err(message(
            "This model does not support the supplied generation controls",
        ));
    }
    if (!capabilities.bpm && request.bpm != 0)
        || (!capabilities.advanced
            && (request.lm_temperature.is_some()
                || !request.keyscale.trim().is_empty()
                || !request.timesignature.trim().is_empty()
                || !request.vocal_language.trim().is_empty()
                || !request.keep_caption))
    {
        return Err(message(
            "This model does not support the supplied generation controls",
        ));
    }
    if !capabilities.advanced && exceeds_native_text(request, model_input) {
        return Err(message(
            "Description, style and lyrics must total at most 8 KiB of UTF-8 text",
        ));
    }
    if [
        request.style.as_str(),
        &request.prompt,
        &request.caption,
        &request.lyrics,
        model_input,
    ]
    .iter()
    .any(|text| text.contains('\0'))
    {
        return Err(message(
            "Description, style and lyrics cannot contain NUL characters",
        ));
    }
    Ok(duration)
}

/// Whether description, style and lyrics together are too long for the native engines.
pub(crate) fn exceeds_native_text(request: &GenerateRequest, model_input: &str) -> bool {
    native_text(request, model_input).exceeded()
}

fn native_text(request: &GenerateRequest, model_input: &str) -> TextBudget {
    let caption_bytes = (request.style.len() + request.prompt.len())
        .max(request.caption.len())
        .max(model_input.len());
    let lyrics_bytes = if request.instrumental && request.lyrics == "[Instrumental]" {
        0
    } else {
        request.lyrics.len()
    };
    TextBudget::bytes(caption_bytes + lyrics_bytes, MAX_NATIVE_TEXT_BYTES)
}

/// The text limit of `validate_effective_request` that this request reaches first.
pub(crate) fn text_budget(
    request: &GenerateRequest,
    capabilities: &GenerationCapabilities,
    model_input: &str,
) -> Option<TextBudget> {
    let native = (!capabilities.advanced).then(|| native_text(request, model_input));
    let characters = capabilities
        .flash_options
        .then(|| crate::flash::text_budget(model_input, &request.lyrics));
    let prompt = request
        .flash
        .as_ref()
        .and_then(|options| options.prompt_budget(&request.lyrics));
    [native, characters, prompt]
        .into_iter()
        .flatten()
        .reduce(TextBudget::tighter)
}

/// Flash always computes with a guidance scale; without a range it accepts only 1, which is off.
/// Songs made before the range was removed state that value.
pub(crate) fn validate_missing_cfg(requested: Option<f64>, flash: bool) -> Result<()> {
    match requested {
        None => Ok(()),
        Some(1.0) if flash => Ok(()),
        Some(_) if flash => Err(message("flash_cfg_unsupported")),
        Some(_) => Err(message(
            "This model does not support the supplied generation controls",
        )),
    }
}

/// Resolve a catalog inference-step range. Zero or omitted means the model default.
pub fn effective_configured_steps(requested: u32, range: &IntegerRange) -> u32 {
    if requested == 0 {
        range.default
    } else {
        requested.clamp(range.min, range.max)
    }
}

/// Resolve a catalog CFG range. Omitted or non-finite values mean the model default.
pub fn effective_cfg_scale(requested: Option<f64>, range: &FloatRange) -> f64 {
    match requested.filter(|value| value.is_finite()) {
        Some(value) => value.clamp(range.min, range.max),
        None => range.default,
    }
}

/// Resolve legacy engine defaults before applying the same limit to every execution path.
pub fn effective_steps(requested: Option<u64>, synthesis: &str) -> u32 {
    match requested.filter(|steps| *steps > 0) {
        Some(steps) => steps.min(u64::from(MAX_INFERENCE_STEPS)) as u32,
        None if synthesis.contains("turbo") => 8,
        None => 50,
    }
}

/// Interpret historical synthesis inputs without editing the original request or claiming missing evidence.
pub fn enrich_metadata(params: &serde_json::Value, meta: &mut serde_json::Value) {
    let limit = if meta["inference_steps_limit"].as_u64() == Some(u64::from(MAX_INFERENCE_STEPS)) {
        MAX_INFERENCE_STEPS
    } else {
        LEGACY_INFERENCE_STEPS_LIMIT
    };
    if let Some(verified) = meta["effective_inference_steps"]
        .as_u64()
        .filter(|steps| (1..=u64::from(MAX_INFERENCE_STEPS)).contains(steps))
    {
        meta["effective_inference_steps"] = verified.min(u64::from(limit)).into();
        return;
    }
    let Some(requested) = meta["inference_steps"].as_u64() else {
        return;
    };
    let synthesis = meta["synth_model"]
        .as_str()
        .or_else(|| params["model_selection"]["synthesis"].as_str());
    if requested == 0 && synthesis.is_none() {
        return;
    }
    let steps = effective_steps(Some(requested), synthesis.unwrap_or_default()).min(limit);
    meta["effective_inference_steps"] = steps.into();
}

#[cfg(test)]
mod duration_tests {
    use super::*;

    #[test]
    fn extended_duration_requires_an_explicit_opt_in_and_a_song_profile() {
        let mut capabilities = GenerationCapabilities::ace_step();
        let mut request = GenerateRequest {
            duration: 900.0,
            ..Default::default()
        };
        assert!(validate_request(&request, &capabilities).is_err());
        request.ignore_recommended_duration = true;
        assert_eq!(validate_request(&request, &capabilities).unwrap(), 900.0);
        request.duration = 900.01;
        assert!(validate_request(&request, &capabilities).is_err());
        request.duration = 900.0;
        capabilities.max_duration = 10;
        capabilities.min_duration = 5;
        assert!(validate_request(&request, &capabilities).is_err());
    }
}
