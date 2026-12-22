use super::{plan_caption, sampler::Sampler, sampling::Sampling};
use crate::{
    error::{message, Result},
    text_budget::TextBudget,
    types::GenerateRequest,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// The engines cut the text for their language model here, without a word.
const MAX_PROMPT_CHARACTERS: usize = 4096;
/// What the engines write around description and lyrics, in the longest form: a song without lyrics.
const PROMPT_FRAME: &str = "# Caption\n\n\n# Lyric\n[Instrumental]\n";
/// Room for description and lyrics together.
pub(crate) const MAX_TEXT_CHARACTERS: usize = MAX_PROMPT_CHARACTERS - PROMPT_FRAME.len();
pub(super) const MAX_SCORE_BYTES: usize = 32 * 1024;

/// Overlaps the service accepts between two pieces of a song, in latent frames (25 per second).
const REDO_FRAMES: [u32; 3] = [12, 16, 32];
const SEMITONES: RangeInclusive<i32> = -12..=12;
const OCTAVES: RangeInclusive<i32> = -2..=2;
const BPM: RangeInclusive<f64> = 0.08..=300.0;
const MAX_LABEL_BYTES: usize = 64;
const MIN_RETAKE_SECONDS: f64 = 0.08;

/// Continue an earlier Flash song from a position. The earlier song stays unchanged.
#[derive(Clone, Debug, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Retake {
    pub song_id: String,
    /// Where the new music starts.
    #[schemars(range(min = MIN_RETAKE_SECONDS))]
    pub seconds: f64,
    /// Go on past the old end, up to the request's duration and with its lyrics.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub extend: bool,
}

/// Options of ACE Music v1 Flash, a model by ACE Music (https://acemusic.ai).
/// Omitted values leave the choice to the model.
#[derive(Clone, Debug, Default, Deserialize, JsonSchema, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct FlashOptions {
    /// Let the model choose the length; the request's duration becomes the upper limit.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub auto_duration: bool,
    /// Write an ABC score before the music.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub compose: Option<bool>,
    /// An ABC score to follow, with a key line (K:) and at least one bar.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(length(max = MAX_SCORE_BYTES))]
    pub score: Option<String>,
    /// Move the whole score.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = *SEMITONES.start(), max = *SEMITONES.end()))]
    pub score_semitones: Option<i32>,
    /// Move only the vocal line of the score, in octaves.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = *OCTAVES.start(), max = *OCTAVES.end()))]
    pub score_octaves: Option<i32>,
    /// Tempo in the model's plan. Like the other plan values it guides the result without a guarantee.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(range(min = *BPM.start(), max = *BPM.end()))]
    pub bpm: Option<f64>,
    /// Key in the model's plan, such as `A minor`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(length(max = MAX_LABEL_BYTES))]
    pub keyscale: Option<String>,
    /// Beats per bar in the model's plan, such as `3` or `4`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(length(max = MAX_LABEL_BYTES))]
    pub timesignature: Option<String>,
    /// Vocal language as an ISO 639 code, such as `en`.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(regex(pattern = "^[a-z]{2,3}$"))]
    pub language: Option<String>,
    /// Replaces the description the model writes into its plan.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(length(max = plan_caption::MAX_CHARACTERS))]
    pub plan_caption: Option<String>,
    /// Let score and music follow only `plan_caption` and no longer the song's description.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub plan_caption_prompt: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampling: Option<Sampling>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampler: Option<Sampler>,
    /// Frames of the previous piece that each piece renders again for a smooth join.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schemars(extend("enum" = REDO_FRAMES))]
    pub redo: Option<u32>,
    /// `false` renders the whole song at once after its last note is written.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub streaming: Option<bool>,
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

    /// The plan description in the form the service keeps it.
    pub(super) fn plan_caption(&self) -> Option<String> {
        self.plan_caption
            .as_deref()
            .and_then(plan_caption::normalized)
    }

    /// How much of its own limit the plan description uses.
    pub(crate) fn plan_caption_budget(&self) -> Option<TextBudget> {
        self.plan_caption()
            .map(|caption| plan_caption::budget(&caption))
    }

    pub(crate) fn validate(&self) -> Result<()> {
        if let Some(score) = self.score() {
            if !is_abc(score) {
                return Err(message("flash_invalid_score"));
            }
        }
        let single_line = |value: &Option<String>| {
            value.as_deref().is_none_or(|value| {
                value.len() <= MAX_LABEL_BYTES && !value.contains(['\n', '\r', '<', '>', '\0'])
            })
        };
        let language = self.language.as_deref().is_none_or(|language| {
            matches!(language.len(), 2 | 3) && language.bytes().all(|b| b.is_ascii_lowercase())
        });
        if self
            .score_semitones
            .is_some_and(|n| !SEMITONES.contains(&n))
            || self.score_octaves.is_some_and(|n| !OCTAVES.contains(&n))
            || self.bpm.is_some_and(|n| !BPM.contains(&n))
            || !single_line(&self.keyscale)
            || !single_line(&self.timesignature)
            || !language
            || self
                .redo
                .is_some_and(|frames| !REDO_FRAMES.contains(&frames))
            || !self.sampling.is_none_or(|sampling| sampling.is_valid())
        {
            return Err(message("flash_invalid_options"));
        }
        if !self
            .plan_caption
            .as_deref()
            .is_none_or(plan_caption::is_valid)
            || (self.plan_caption_prompt && self.plan_caption().is_none())
        {
            return Err(message("flash_invalid_plan_caption"));
        }
        if self.retake.as_ref().is_some_and(|retake| {
            !retake.seconds.is_finite() || retake.seconds < MIN_RETAKE_SECONDS
        }) {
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

/// Room for description and lyrics. They count as typed, although the engines drop spaces around
/// lines, because the publisher's service also limits the text before it does so.
pub(crate) fn text_budget(request: &GenerateRequest, description: &str) -> TextBudget {
    let lyrics = if request.instrumental {
        ""
    } else {
        &request.lyrics
    };
    TextBudget::characters(&[description, lyrics], MAX_TEXT_CHARACTERS)
}

/// The same room where the plan description replaces the one the model reads first.
pub(crate) fn plan_text_budget(request: &GenerateRequest) -> Option<TextBudget> {
    let options = request.flash.as_ref()?;
    let description = options
        .plan_caption()
        .filter(|_| options.plan_caption_prompt)?;
    Some(text_budget(request, &description))
}

pub(crate) fn validate_text(request: &GenerateRequest, description: &str) -> Result<()> {
    let exceeded = |budget: TextBudget| budget.exceeded();
    if exceeded(text_budget(request, description))
        || plan_text_budget(request).is_some_and(exceeded)
    {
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
            json!({"score": "X:1\nK:C\nCDEF|", "score_octaves": -2}),
            json!({"plan_caption": "warm jazz", "plan_caption_prompt": true}),
            json!({"sampler": "euler", "redo": 32, "streaming": false}),
            json!({"sampler": "ab3", "sampling": {"music": {"top_k": 1}}}),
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
            json!({"score_octaves": 3}),
            json!({"plan_caption": "N/A"}),
            json!({"plan_caption": " ", "plan_caption_prompt": true}),
            json!({"redo": 24}),
            json!({"sampling": {"abc": {"temperature": 2.5}}}),
            json!({"retake": {"song_id": "a", "seconds": 0}}),
        ] {
            assert!(options(invalid.clone()).validate().is_err(), "{invalid}");
        }
    }
}
