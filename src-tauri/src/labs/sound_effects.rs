//! Sound effects of 1 to 60 seconds. The switch only widens the length of a model that every build
//! already offers, so it has no engine, profile or download of its own.
use crate::{
    audio_facts::{crossfade_pcm16, wav_facts, WavAssembly},
    catalog::{self, GenerationCapabilities, Selection},
    error::Result,
    types::Settings,
};

const MODEL: &str = "stable-audio-3-small-sfx";
const MIN_SECONDS: u32 = 1;
const MAX_SECONDS: u32 = 60;
/// Shorter sounds are cut from a longer one.
const SHORTEST_UNCUT_SECONDS: f64 = 5.0;
const EXTRA_SECONDS: f64 = 1.0;
const FADE_MILLISECONDS: usize = 20;

fn matches(selection: &Selection) -> bool {
    selection.synthesis.starts_with(MODEL)
}

fn widen(capabilities: &mut GenerationCapabilities) {
    capabilities.min_duration = MIN_SECONDS;
    capabilities.max_duration = MAX_SECONDS;
    capabilities.sound_effects = true;
}

/// Widen the sound effects model while its switch is on. Everything else stays as the catalog has it.
pub(crate) fn apply(
    settings: &Settings,
    selection: &Selection,
    capabilities: &mut GenerationCapabilities,
) {
    if settings.labs_sound_effects && matches(selection) {
        widen(capabilities);
    }
}

/// What a model offers new and repeated songs with the current switch.
pub(crate) fn capabilities(
    settings: &Settings,
    selection: &Selection,
) -> Result<GenerationCapabilities> {
    let mut capabilities = catalog::capabilities(selection)?;
    apply(settings, selection, &mut capabilities);
    Ok(capabilities)
}

/// What the engine may render. An accepted job still runs after the switch was turned off.
pub(crate) fn engine_capabilities(
    selection: &Selection,
    capabilities: &GenerationCapabilities,
) -> GenerationCapabilities {
    let mut capabilities = capabilities.clone();
    if matches(selection) {
        widen(&mut capabilities);
    }
    capabilities
}

/// The length to request from the engine. The model falls silent up to a second before the end,
/// which leaves half of a very short sound empty.
pub(crate) fn rendered_seconds(seconds: f64) -> f64 {
    if seconds < SHORTEST_UNCUT_SECONDS {
        seconds + EXTRA_SECONDS
    } else {
        seconds
    }
}

/// Cut a PCM16 WAV to the requested length and fade out its end, so that the cut does not click.
pub(crate) fn cut(wav: &[u8], seconds: f64) -> Result<Vec<u8>> {
    let facts = wav_facts(wav)?;
    let mut sound = WavAssembly::default();
    sound.append(wav)?;
    let mut wav = sound.finish(seconds)?;
    let channels = facts.channels as usize;
    let fade = facts.sample_rate_hz as usize * FADE_MILLISECONDS / 1000 * channels * 2;
    let start = wav.len().saturating_sub(fade);
    crossfade_pcm16(&mut wav[start..], &vec![0; fade], channels);
    Ok(wav)
}

#[cfg(test)]
pub(crate) mod tests;
