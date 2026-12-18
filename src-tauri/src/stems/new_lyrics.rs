//! Labs: sing replacement lyrics along the melody of an isolated vocal track.

use crate::{
    error::{message, Result},
    state::AppState,
    types::Settings,
};
use serde::Deserialize;
use serde_json::{json, Value};

pub(super) const TRACK: &str = "vocals";
pub(super) const FAMILIES: &[&str] = &["acestep-v15-sft", "acestep-v15-xl-sft"];
const CAPTION: &str =
    "a cappella, clear solo lead vocal, dry close recording, no instruments, no backing vocals";
const MAX_LYRICS: usize = 10_000;

#[derive(Deserialize)]
pub struct NewLyrics {
    /// Role of the isolated vocal that provides the melody.
    pub source: String,
    pub text: String,
    pub vocal_language: String,
}

impl NewLyrics {
    pub(super) fn validate(&self, settings: &Settings) -> Result<()> {
        if !settings.labs_new_lyrics {
            return Err(message("labs_disabled"));
        }
        if self.text.trim().is_empty() || self.text.chars().count() > MAX_LYRICS {
            return Err(message("stem_new_lyrics_invalid"));
        }
        Ok(())
    }

    /// Describe the new vocal. Key and tempo of a library song keep the take from being transposed.
    pub(super) fn request(&self, voice: &str, song_id: Option<&str>, state: &AppState) -> Value {
        let caption = if voice.is_empty() {
            CAPTION.to_owned()
        } else {
            format!("{CAPTION}, {voice}")
        };
        let mut request = song_id.and_then(|id| state.db.song(id).ok()).map_or_else(
            || json!({}),
            |song| musical_context(song.result_meta.as_ref(), &song.params),
        );
        request["caption"] = json!(caption);
        request["lyrics"] = json!(self.text.trim());
        request["vocal_language"] = json!(self.vocal_language);
        request
    }
}

/// Prefer the values the model planned over the requested ones, which may still be automatic.
fn musical_context(planned: Option<&Value>, params: &Value) -> Value {
    let mut context = json!({});
    for field in ["bpm", "keyscale", "timesignature"] {
        let known = [planned, Some(params)]
            .into_iter()
            .flatten()
            .map(|values| &values[field])
            .find(|value| {
                value.as_f64().is_some_and(|number| number > 0.0)
                    || value.as_str().is_some_and(|text| !text.is_empty())
            });
        if let Some(value) = known {
            context[field] = value.clone();
        }
    }
    context
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lyrics(text: &str) -> NewLyrics {
        NewLyrics {
            source: "vocals".into(),
            text: text.into(),
            vocal_language: "de".into(),
        }
    }

    #[test]
    fn new_lyrics_need_the_labs_switch_and_some_text() {
        let error = |text: &str, enabled: bool| {
            let settings = Settings {
                labs_new_lyrics: enabled,
                ..Default::default()
            };
            lyrics(text)
                .validate(&settings)
                .err()
                .map(|error| error.to_string())
        };
        assert!(!Settings::default().labs_new_lyrics);
        assert_eq!(error("Neue Zeile", false).unwrap(), "labs_disabled");
        assert_eq!(error(" \n", true).unwrap(), "stem_new_lyrics_invalid");
        assert_eq!(
            error(&"a".repeat(MAX_LYRICS + 1), true).unwrap(),
            "stem_new_lyrics_invalid"
        );
        assert_eq!(error("Neue Zeile", true), None);
    }

    #[test]
    fn planned_key_and_tempo_win_over_automatic_requests() {
        let params = json!({"bpm": 0, "keyscale": "", "timesignature": "3"});
        let planned = json!({"bpm": 92, "keyscale": "G major"});
        assert_eq!(
            musical_context(Some(&planned), &params),
            json!({"bpm": 92, "keyscale": "G major", "timesignature": "3"})
        );
        assert_eq!(
            musical_context(None, &params),
            json!({"timesignature": "3"})
        );
    }
}
