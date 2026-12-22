use super::MAX_SECONDS;
use crate::{
    error::{message, Error, Result},
    flash::FlashOptions,
    types::GenerateRequest,
};
use serde::Serialize;
use std::ops::RangeInclusive;
use unicode_normalization::UnicodeNormalization;

/// Limit of the engine for description and lyrics together.
const MAX_TEXT_BYTES: usize = 4_000;
const MAX_KEY_BYTES: usize = 32;
const BPM: RangeInclusive<f64> = 1.0..=300.0;
const BEATS: RangeInclusive<u32> = 1..=16;

/// The request file of the engine, which treats unknown fields as errors. Omitted values take its defaults.
#[derive(Debug, PartialEq, Serialize)]
pub struct EngineRequest {
    caption: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    lyrics: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<String>,
    pub(super) duration_seconds: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    bpm: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    keyscale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    timesignature: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    seed: Option<u32>,
}

impl EngineRequest {
    /// Translate a request of the app. Whatever the engine cannot do is an error, never ignored.
    pub fn new(request: &GenerateRequest, caption: &str) -> Result<Self> {
        let options = request.flash.clone().unwrap_or_default();
        ensure_supported(request, &options)?;
        let caption = composed(caption);
        let lyrics = (!request.instrumental).then(|| composed(request.lyrics.trim()));
        if caption.len() + lyrics.as_ref().map_or(0, String::len) > MAX_TEXT_BYTES {
            return Err(message("flash_vulkan_text_too_long"));
        }
        Ok(Self {
            caption,
            language: language(&options, lyrics.is_some())?,
            lyrics,
            duration_seconds: whole_seconds(request.duration)?,
            bpm: options.bpm.map(whole_bpm).transpose()?,
            keyscale: options.keyscale.map(key).transpose()?,
            timesignature: options.timesignature.map(beats).transpose()?,
            seed: u32::try_from(request.seed).ok(),
        })
    }

    pub(super) fn has_vocals(&self) -> bool {
        self.lyrics.is_some()
    }
}

/// The engine tokenizes letters as they come, so a decomposed umlaut would become other tokens.
fn composed(text: &str) -> String {
    text.nfc().collect()
}

fn invalid() -> Error {
    message("flash_vulkan_invalid_options")
}

fn ensure_supported(request: &GenerateRequest, options: &FlashOptions) -> Result<()> {
    let supported = FlashOptions {
        bpm: options.bpm,
        keyscale: options.keyscale.clone(),
        timesignature: options.timesignature.clone(),
        language: options.language.clone(),
        ..Default::default()
    };
    if request.variants != 1 || request.lora.is_some() || *options != supported {
        return Err(message("flash_vulkan_unsupported_option"));
    }
    Ok(())
}

/// Lyrics need a language. For instrumental music it has no meaning.
fn language(options: &FlashOptions, vocals: bool) -> Result<Option<String>> {
    match &options.language {
        None if !vocals => Ok(None),
        Some(_) if !vocals => Err(invalid()),
        Some(code) if code.len() == 2 && code.bytes().all(|byte| byte.is_ascii_lowercase()) => {
            Ok(Some(code.clone()))
        }
        _ => Err(message("flash_vulkan_language_required")),
    }
}

fn whole_seconds(duration: f64) -> Result<u32> {
    if duration.fract() != 0.0 || !(1.0..=f64::from(MAX_SECONDS)).contains(&duration) {
        return Err(message("flash_vulkan_invalid_duration"));
    }
    Ok(duration as u32)
}

fn whole_bpm(bpm: f64) -> Result<u32> {
    if bpm.fract() != 0.0 || !BPM.contains(&bpm) {
        return Err(invalid());
    }
    Ok(bpm as u32)
}

fn key(key: String) -> Result<String> {
    if key.is_empty() || key.len() > MAX_KEY_BYTES || key.contains('\n') {
        return Err(invalid());
    }
    Ok(key)
}

fn beats(meter: String) -> Result<u32> {
    meter
        .parse()
        .ok()
        .filter(|beats| BEATS.contains(beats))
        .ok_or_else(invalid)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn translate(changes: Value) -> std::result::Result<Value, String> {
        let mut request = json!({"instrumental": true, "duration": 30, "seed": 7});
        let changes = changes.as_object().unwrap().clone();
        request.as_object_mut().unwrap().extend(changes);
        let request = serde_json::from_value(request).unwrap();
        EngineRequest::new(&request, "Warm jazz")
            .map(|request| serde_json::to_value(request).unwrap())
            .map_err(|error| error.to_string())
    }

    #[test]
    fn supported_options_reach_the_engine_in_its_own_form() {
        assert_eq!(
            translate(json!({})).unwrap(),
            json!({"caption": "Warm jazz", "duration_seconds": 30, "seed": 7})
        );
        let vocals = json!({"instrumental": false, "lyrics": " [verse]\nHallo ", "duration": 12,
            "seed": 4_294_967_295u32,
            "flash": {"bpm": 96, "keyscale": "D minor", "timesignature": "3", "language": "de"}});
        assert_eq!(
            translate(vocals).unwrap(),
            json!({"caption": "Warm jazz", "lyrics": "[verse]\nHallo", "language": "de",
                "duration_seconds": 12, "bpm": 96, "keyscale": "D minor", "timesignature": 3,
                "seed": 4_294_967_295u32})
        );
    }

    #[test]
    fn decomposed_letters_reach_the_engine_composed() {
        let request = json!({"instrumental": false, "lyrics": "Scho\u{308}ne Gru\u{308}ße",
            "duration": 30, "flash": {"language": "de"}});
        let request = serde_json::from_value(request).unwrap();
        let request = EngineRequest::new(&request, "Cafe\u{301}").unwrap();
        assert_eq!(request.caption, "Caf\u{e9}");
        assert_eq!(request.lyrics.unwrap(), "Sch\u{f6}ne Gr\u{fc}ße");
    }

    #[test]
    fn options_the_engine_lacks_are_refused_instead_of_ignored() {
        for options in [
            json!({"score": "X:1\nK:C\nCDEF|"}),
            json!({"compose": true}),
            json!({"auto_duration": true}),
            json!({"sampler": "euler"}),
            json!({"plan_caption": "warm"}),
            json!({"retake": {"song_id": "a", "seconds": 5}}),
        ] {
            assert_eq!(
                translate(json!({"flash": options})),
                Err("flash_vulkan_unsupported_option".into()),
                "{options}"
            );
        }
        for seed in [7, -1] {
            assert_eq!(
                translate(json!({"variants": 2, "seed": seed})),
                Err("flash_vulkan_unsupported_option".into())
            );
        }
        let lora = json!({"lora": {"id": "voice", "scale": 1.0}});
        assert_eq!(
            translate(lora),
            Err("flash_vulkan_unsupported_option".into())
        );
    }

    #[test]
    fn values_outside_the_contract_are_refused() {
        for (changes, reason) in [
            (json!({"flash": {"bpm": 90.5}}), "invalid_options"),
            (json!({"flash": {"bpm": 0.5}}), "invalid_options"),
            (
                json!({"flash": {"timesignature": "4/4"}}),
                "invalid_options",
            ),
            (json!({"flash": {"timesignature": "17"}}), "invalid_options"),
            (json!({"flash": {"keyscale": ""}}), "invalid_options"),
            (json!({"duration": 31}), "invalid_duration"),
            (json!({"duration": 0}), "invalid_duration"),
            (json!({"duration": 10.5}), "invalid_duration"),
            (json!({"flash": {"language": "de"}}), "invalid_options"),
            (
                json!({"instrumental": false, "lyrics": "la"}),
                "language_required",
            ),
            (
                json!({"instrumental": false, "lyrics": "la", "flash": {"language": "deu"}}),
                "language_required",
            ),
            (
                json!({"instrumental": false, "lyrics": "ä".repeat(2_000), "flash": {"language": "de"}}),
                "text_too_long",
            ),
        ] {
            assert_eq!(
                translate(changes.clone()),
                Err(format!("flash_vulkan_{reason}")),
                "{changes}"
            );
        }
    }
}
