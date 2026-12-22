use super::{
    super::{request, LabsEngine},
    MAX_SECONDS, MIN_SECONDS,
};
use crate::{
    error::{Error, Result},
    generation_limits::exceeds_native_text,
    types::GenerateRequest,
};
use serde::{Deserialize, Serialize};

/// The engine reads 4096 characters, including headings it adds around description and lyrics.
const MAX_TEXT_CHARACTERS: usize = 4_000;

/// Options that only this engine has.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct AcemusicCppOptions {
    /// Keep one model at a time in the memory of the graphics card.
    pub low_vram: bool,
}

/// The request file of the engine. It ignores unknown fields and chooses omitted values itself.
#[derive(Debug, PartialEq, Serialize)]
pub struct EngineRequest {
    caption: String,
    /// Empty for instrumental music.
    lyrics: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    language: Option<String>,
    pub(super) duration: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    bpm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    keyscale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    timesignature: Option<String>,
    /// The publisher's program draws the notes and the sound from the same seed.
    lm_seed: i64,
    seed: i64,
    output_format: &'static str,
    /// An argument of the engine rather than a part of its request.
    #[serde(skip)]
    pub(super) low_vram: bool,
}

impl EngineRequest {
    /// Translate a request of the app. Whatever the engine cannot do here is an error, never ignored.
    pub fn new(request: &GenerateRequest, caption: &str) -> Result<Self> {
        let options = request.flash.clone().unwrap_or_default();
        if !request::is_supported(request, &options) {
            return Err(error("unsupported_option"));
        }
        // The queue refuses such a text too, but only with a message for all engines.
        if exceeds_native_text(request, caption) {
            return Err(error("text_too_long"));
        }
        let caption = request::composed(caption);
        let lyrics = match request.instrumental {
            true => String::new(),
            false => request::composed(request.lyrics.trim()),
        };
        if caption.chars().count() + lyrics.chars().count() > MAX_TEXT_CHARACTERS {
            return Err(error("text_too_long"));
        }
        if options.language.is_some() && lyrics.is_empty() {
            return Err(error("invalid_options"));
        }
        let engine_options = request.inference_options.acemusic_cpp.as_ref();
        Ok(Self {
            caption,
            lyrics,
            language: options.language.map(plan_language),
            duration: whole_seconds(request.duration)?,
            bpm: options.bpm,
            keyscale: options.keyscale,
            timesignature: options.timesignature,
            lm_seed: request.seed,
            seed: request.seed,
            output_format: "wav32",
            low_vram: engine_options.is_some_and(|options| options.low_vram),
        })
    }

    pub(super) fn has_vocals(&self) -> bool {
        !self.lyrics.is_empty()
    }
}

fn error(reason: &str) -> Error {
    LabsEngine::AcemusicCpp.error(reason)
}

/// YAML 1.1 reads a bare `no` as false, so the model was trained with quotes around Norwegian.
fn plan_language(code: String) -> String {
    match code.as_str() {
        "no" => "'no'".into(),
        _ => code,
    }
}

fn whole_seconds(duration: f64) -> Result<u32> {
    let accepted = f64::from(MIN_SECONDS)..=f64::from(MAX_SECONDS);
    if duration.fract() != 0.0 || !accepted.contains(&duration) {
        return Err(error("invalid_duration"));
    }
    Ok(duration as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn request(changes: Value) -> std::result::Result<EngineRequest, String> {
        let mut request = json!({"instrumental": true, "duration": 30, "seed": 7});
        let changes = changes.as_object().unwrap().clone();
        request.as_object_mut().unwrap().extend(changes);
        let request = serde_json::from_value(request).unwrap();
        EngineRequest::new(&request, "Warm jazz").map_err(|error| error.to_string())
    }

    fn translate(changes: Value) -> std::result::Result<Value, String> {
        request(changes).map(|request| serde_json::to_value(request).unwrap())
    }

    #[test]
    fn supported_options_reach_the_engine_in_its_own_form() {
        assert_eq!(
            translate(json!({})).unwrap(),
            json!({"caption": "Warm jazz", "lyrics": "", "duration": 30, "lm_seed": 7, "seed": 7,
                "output_format": "wav32"})
        );
        let vocals = json!({"instrumental": false, "lyrics": " [verse]\nHallo ", "duration": 600,
            "seed": 4_294_967_295u32,
            "flash": {"bpm": 96.5, "keyscale": "D minor", "timesignature": "3", "language": "de"}});
        assert_eq!(
            translate(vocals).unwrap(),
            json!({"caption": "Warm jazz", "lyrics": "[verse]\nHallo", "language": "de",
                "duration": 600, "bpm": 96.5, "keyscale": "D minor", "timesignature": "3",
                "lm_seed": 4_294_967_295u32, "seed": 4_294_967_295u32, "output_format": "wav32"})
        );
    }

    #[test]
    fn the_language_is_optional_and_norwegian_stays_a_text() {
        let language = |options: Value| {
            let song = json!({"instrumental": false, "lyrics": "la", "flash": options});
            translate(song).unwrap()["language"].clone()
        };
        assert_eq!(language(json!({})), Value::Null);
        assert_eq!(language(json!({"language": "no"})), "'no'");
    }

    #[test]
    fn low_vram_is_off_unless_the_request_asks_for_it() {
        assert!(!request(json!({})).unwrap().low_vram);
        let chosen = request(json!({"acemusic_cpp": {"low_vram": true}})).unwrap();
        assert!(chosen.low_vram);
        assert!(serde_json::to_value(chosen).unwrap()["low_vram"].is_null());
    }

    #[test]
    fn decomposed_letters_reach_the_engine_composed() {
        let request =
            json!({"instrumental": false, "lyrics": "Scho\u{308}ne Gru\u{308}ße", "duration": 30});
        let request = serde_json::from_value(request).unwrap();
        let request = EngineRequest::new(&request, "Cafe\u{301}").unwrap();
        assert_eq!(request.caption, "Caf\u{e9}");
        assert_eq!(request.lyrics, "Sch\u{f6}ne Gr\u{fc}ße");
    }

    #[test]
    fn options_the_engine_lacks_here_are_refused_instead_of_ignored() {
        for options in [
            json!({"flash": {"score": "X:1\nK:C\nCDEF|"}}),
            json!({"flash": {"compose": true}}),
            json!({"flash": {"auto_duration": true}}),
            json!({"flash": {"sampler": "euler"}}),
            json!({"flash": {"plan_caption": "warm"}}),
            json!({"flash": {"retake": {"song_id": "a", "seconds": 5}}}),
            json!({"flash": {"retake": {"song_id": "a", "seconds": 5, "extend": true}}}),
            json!({"lora": {"id": "voice", "scale": 1.0}}),
            json!({"reference_audio": "song.wav"}),
            json!({"remix": {"mode": "cover", "source_song_id": "a"}}),
            json!({"variants": 2}),
        ] {
            let refused = translate(options.clone());
            assert_eq!(
                refused,
                Err("acemusic_cpp_unsupported_option".into()),
                "{options}"
            );
        }
    }

    #[test]
    fn values_outside_the_contract_are_refused() {
        for (changes, reason) in [
            (json!({"duration": 601}), "invalid_duration"),
            (json!({"duration": 4}), "invalid_duration"),
            (json!({"duration": 10.5}), "invalid_duration"),
            (json!({"flash": {"language": "de"}}), "invalid_options"),
            (
                json!({"instrumental": false, "lyrics": "ä".repeat(3_992)}),
                "text_too_long",
            ),
        ] {
            assert_eq!(
                translate(changes.clone()),
                Err(format!("acemusic_cpp_{reason}")),
                "{changes}"
            );
        }
        let longest = json!({"instrumental": false, "lyrics": "ä".repeat(3_991)});
        assert!(
            translate(longest).is_ok(),
            "the limit counts characters, not bytes"
        );
    }
}
