use crate::error::{message, Result};
use serde::{Deserialize, Serialize};

/// Limit of the service for description and lyrics together, in characters.
const MAX_TEXT_CHARACTERS: usize = 4096;
pub(super) const MAX_SCORE_BYTES: usize = 32 * 1024;

/// Continue an earlier Flash song from a position. The earlier song stays unchanged.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Retake {
    pub song_id: String,
    pub seconds: f64,
    /// Go on past the old end, up to the request's duration and with its lyrics.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub extend: bool,
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct FlashOptions {
    /// Let the model choose the length; the request's duration becomes the upper limit.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub auto_duration: bool,
    /// Write an ABC score before the music.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compose: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_semitones: Option<i32>,
    /// Values written into the model's plan. They guide the result and are not guaranteed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bpm: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyscale: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timesignature: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retake: Option<Retake>,
    /// The song whose score this version follows. Only a reference: the song may be deleted.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_song_id: Option<String>,
}

impl FlashOptions {
    pub(crate) fn score(&self) -> Option<&str> {
        self.score
            .as_deref()
            .map(str::trim)
            .filter(|score| !score.is_empty())
    }

    pub(crate) fn validate(&self) -> Result<()> {
        if let Some(score) = self.score() {
            if !is_abc(score) {
                return Err(message("flash_invalid_score"));
            }
        }
        let single_line = |value: &Option<String>| {
            value.as_deref().is_none_or(|value| {
                value.len() <= 64 && !value.contains(['\n', '\r', '<', '>', '\0'])
            })
        };
        let language = self.language.as_deref().is_none_or(|language| {
            matches!(language.len(), 2 | 3) && language.bytes().all(|b| b.is_ascii_lowercase())
        });
        if self
            .score_semitones
            .is_some_and(|n| !(-12..=12).contains(&n))
            || self.bpm.is_some_and(|n| !(0.08..=300.0).contains(&n))
            || !single_line(&self.keyscale)
            || !single_line(&self.timesignature)
            || !language
        {
            return Err(message("flash_invalid_options"));
        }
        if self
            .retake
            .as_ref()
            .is_some_and(|retake| !retake.seconds.is_finite() || retake.seconds < 0.08)
        {
            return Err(message("flash_invalid_retake"));
        }
        Ok(())
    }
}

/// Check the header and one bar locally; the service performs the full musical validation.
fn is_abc(score: &str) -> bool {
    score.len() <= MAX_SCORE_BYTES
        && !score.contains('\0')
        && score
            .split_once("K:")
            .is_some_and(|(_, music)| music.contains('|'))
}

pub(crate) fn validate_text(caption: &str, lyrics: &str) -> Result<()> {
    if caption.chars().count() + lyrics.chars().count() > MAX_TEXT_CHARACTERS {
        return Err(message("flash_text_too_long"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_values_the_service_would_refuse() {
        let options = |value| serde_json::from_value::<FlashOptions>(value).unwrap();
        use serde_json::json;
        for valid in [
            json!({}),
            json!({"score": "X:1\nK:C\nCDEF|"}),
            json!({"score": "  "}),
            json!({"bpm": 90, "keyscale": "A minor", "timesignature": "4", "language": "de"}),
            json!({"retake": {"song_id": "a", "seconds": 12.0}}),
            json!({"retake": {"song_id": "a", "seconds": 12.0, "extend": true}}),
            json!({"score": "X:1\nK:C\nCDEF|", "source_song_id": "deleted"}),
        ] {
            assert!(options(valid).validate().is_ok());
        }
        for invalid in [
            json!({"score": "CDEF|"}),
            json!({"score": "K:C\nCDEF"}),
            json!({"bpm": 301}),
            json!({"keyscale": "C\nmajor"}),
            json!({"language": "German"}),
            json!({"score_semitones": 13}),
            json!({"retake": {"song_id": "a", "seconds": 0}}),
        ] {
            assert!(options(invalid.clone()).validate().is_err(), "{invalid}");
        }
        assert!(validate_text(&"ä".repeat(4000), &"x".repeat(96)).is_ok());
        assert!(validate_text(&"ä".repeat(4000), &"x".repeat(97)).is_err());
    }
}
