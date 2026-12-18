use crate::error::{message, Result};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
struct Answer {
    acoustic: Music,
    modern: Music,
}

#[derive(Deserialize)]
struct Music {
    style: String,
    mood: String,
    ensemble: String,
    opening: String,
    development: String,
    ending: String,
    bpm: u16,
    timesignature: String,
}

impl Music {
    /// Keep the visual interpretation out of the music prompt and the operation history.
    fn suggestion(self) -> Result<Value> {
        let phrases = [
            &self.ensemble,
            &self.opening,
            &self.development,
            &self.ending,
        ]
        .map(|s| s.trim().trim_end_matches(['.', ',']));
        let valid = |text: &str| {
            !text.trim().is_empty() && text.len() <= 150 && !text.chars().any(char::is_control)
        };
        if !valid(&self.style)
            || !valid(&self.mood)
            || !phrases.iter().all(|s| valid(s))
            || !(51..=180).contains(&self.bpm)
            || !matches!(self.timesignature.as_str(), "2" | "3" | "4" | "6")
        {
            return Err(message("vision_invalid_result"));
        }
        Ok(json!({
            "prompt":phrases.join(". "), "style":format!("{}, {}", self.style.trim(), self.mood.trim()),
            "bpm":self.bpm, "timesignature":self.timesignature,
        }))
    }
}

pub(super) fn suggestions(output: &[u8]) -> Result<Value> {
    let answer: Answer =
        serde_json::from_slice(output).map_err(|_| message("vision_invalid_result"))?;
    Ok(json!({"suggestions":[answer.acoustic.suggestion()?, answer.modern.suggestion()?]}))
}
