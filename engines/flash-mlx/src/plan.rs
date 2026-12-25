//! Prompts and the plan the language model writes before the music, byte for byte as trained.

use crate::yaml;
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::Value;

pub const TOKENS_PER_SECOND: f64 = 25.0;
pub const MAX_SECONDS: f64 = 600.0;
pub const INSTRUMENTAL: &str = "[Instrumental]";
const MIN_PLANNED_SECONDS: f64 = 30.0;
const PROMPT_LIMIT: usize = 4096;
const CAPTION_LIMIT: usize = 2048;
/// What the model writes when it has nothing to say.
const PLACEHOLDERS: [&str; 4] = ["", "n/a", "none", "null"];
const THINK: &str = "<think>";
const THINK_END: &str = "</think>";

/// Plan fields in the order the model writes them.
const FIELDS: [&str; 6] = [
    "bpm",
    "caption",
    "duration",
    "keyscale",
    "language",
    "timesignature",
];

/// Values the request fixes; the model continues after them.
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Given {
    pub bpm: Option<f64>,
    pub keyscale: Option<String>,
    pub timesignature: Option<String>,
    pub language: Option<String>,
    pub duration: Option<f64>,
}

impl Given {
    /// Number of values a request can fix.
    pub const FIELDS: usize = 5;

    pub fn get(&self, field: &str) -> Option<String> {
        match field {
            "bpm" => self.bpm.map(|bpm| bpm.to_string()),
            "duration" => self
                .duration
                .map(|seconds| seconds.min(MAX_SECONDS).to_string()),
            "keyscale" => self.keyscale.clone(),
            "timesignature" => self.timesignature.clone(),
            // YAML 1.1 reads a bare `no` as false, so the model was trained with quotes.
            "language" => self.language.as_ref().map(|code| match code.as_str() {
                "no" => "'no'".into(),
                code => code.into(),
            }),
            _ => None,
        }
    }

    /// Fill the values the request leaves open.
    pub fn or(self, other: Self) -> Self {
        Self {
            bpm: self.bpm.or(other.bpm),
            keyscale: self.keyscale.or(other.keyscale),
            timesignature: self.timesignature.or(other.timesignature),
            language: self.language.or(other.language),
            duration: self.duration.or(other.duration),
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Plan {
    pub bpm: Option<String>,
    pub caption: Option<String>,
    pub duration: f64,
    pub keyscale: Option<String>,
    pub language: Option<String>,
    pub timesignature: Option<String>,
}

fn scalar(value: &Value) -> Option<String> {
    let text = match value {
        Value::String(text) => text.trim().to_owned(),
        Value::Number(number) => number.to_string(),
        _ => return None,
    };
    (!PLACEHOLDERS.contains(&text.to_lowercase().as_str())).then_some(text)
}

impl Plan {
    /// Read a closed plan. `duration` is the length as written.
    pub fn parse(text: &str) -> Result<Self> {
        let body = text.trim().trim_start_matches(THINK);
        let body = body
            .strip_suffix(THINK_END)
            .context("The model did not close the plan")?;
        let values: serde_yaml_ng::Mapping =
            serde_yaml_ng::from_str(body).context("The model wrote an invalid plan")?;
        let field = |name: &str| values.get(name).and_then(scalar);
        let duration: f64 = field("duration")
            .and_then(|value| value.parse().ok())
            .context("The plan has no duration")?;
        ensure!(
            duration.is_finite() && duration > 0.0,
            "The plan has no usable duration"
        );
        Ok(Self {
            bpm: field("bpm"),
            caption: field("caption"),
            duration,
            keyscale: field("keyscale"),
            language: field("language"),
            timesignature: field("timesignature"),
        })
    }

    /// The length to use: a requested one as written, the model's own within the usual range.
    pub fn seconds(&self, requested: bool) -> f64 {
        match requested {
            true => self.duration,
            false => self.duration.clamp(MIN_PLANNED_SECONDS, MAX_SECONDS),
        }
    }
}

/// Replace the plan's duration line so the music prefix states the length really used.
pub fn with_duration(text: &str, seconds: f64) -> String {
    text.split_inclusive('\n')
        .map(|line| match line.starts_with("duration:") {
            true => format!("duration: {seconds}\n"),
            false => line.to_owned(),
        })
        .collect()
}

/// Marks without a glyph, such as the byte order mark of a pasted file.
fn is_invisible(character: char) -> bool {
    character == '\u{feff}' || (character.is_control() && !character.is_whitespace())
}

/// A description for the plan on one line without invisible marks, or `None` for an empty one.
pub fn usable_caption(caption: &str) -> Result<Option<String>> {
    let caption = caption.replace(is_invisible, "");
    let caption = caption.split_whitespace().collect::<Vec<_>>().join(" ");
    if caption.is_empty() {
        return Ok(None);
    }
    ensure!(
        caption.chars().count() <= CAPTION_LIMIT,
        "plan_caption must fit {CAPTION_LIMIT} characters"
    );
    ensure!(
        !PLACEHOLDERS.contains(&caption.to_lowercase().as_str()),
        "plan_caption must be a description, not a placeholder such as N/A"
    );
    let closes = |(start, mark): (usize, &str)| {
        caption[start + mark.len()..]
            .split_once('|')
            .is_some_and(|(_, after)| after.starts_with('>'))
    };
    ensure!(
        !caption.contains(THINK)
            && !caption.contains(THINK_END)
            && !caption.match_indices("<|").any(closes),
        "plan_caption cannot contain model markers such as </think>"
    );
    Ok(Some(caption))
}

/// The plan the model would have written for a finished song.
pub fn written(caption: &str, given: &Given) -> String {
    let caption = caption.split_whitespace().collect::<Vec<_>>().join(" ");
    let entries = FIELDS.iter().filter_map(|field| match *field {
        "caption" => Some(yaml::entry(field, &caption) + "\n"),
        field => Some(format!("{field}: {}\n", given.get(field)?)),
    });
    format!("{THINK}\n{}{THINK_END}", entries.collect::<String>())
}

/// Put `caption` in the plan in place of the model's own, or at its end when it has none.
pub fn with_caption(text: &str, caption: &str) -> String {
    let entry = yaml::entry("caption", caption) + "\n";
    let end = text.find(THINK_END).unwrap_or(text.len());
    let (body, rest) = text.split_at(end);
    let mut lines = body.split_inclusive('\n').peekable();
    let (mut written, mut replaced) = (String::new(), false);
    while let Some(line) = lines.next() {
        if replaced || !line.starts_with("caption:") {
            written.push_str(line);
            continue;
        }
        // The value goes on as long as the lines are indented or empty.
        while lines
            .next_if(|next| next.starts_with([' ', '\n']))
            .is_some()
        {}
        written.push_str(&entry);
        replaced = true;
    }
    if !replaced {
        written = format!("{}\n{entry}", written.trim_end());
    }
    written + rest
}

/// Cut the plan at the first given field it misses or changes, and write that field as given.
///
/// Returns `None` once every given field reads as requested.
pub fn corrected_prefix(text: &str, given: &Given) -> Option<String> {
    let mut position = 0;
    let mut written = Vec::new();
    for line in text.split_inclusive('\n') {
        if let Some((name, value)) = line.split_once(':') {
            if FIELDS.contains(&name) {
                written.push((position, name, value.trim()));
            }
        }
        position += line.len();
    }
    FIELDS.iter().enumerate().find_map(|(order, field)| {
        let wanted = given.get(field)?;
        let found = written.iter().find(|(_, name, _)| name == field);
        let cut = match found {
            Some((_, _, value)) if *value == wanted => return None,
            Some((start, ..)) => *start,
            None => written
                .iter()
                .filter(|(_, name, _)| FIELDS[order + 1..].contains(name))
                .map(|(start, ..)| *start)
                .min()
                .or_else(|| text.find(THINK_END))
                .unwrap_or(text.len()),
        };
        Some(format!("{}{field}: {wanted}\n", &text[..cut]))
    })
}

/// Lyrics made of section tags only ask for an instrumental.
pub fn is_instrumental(lyrics: &str) -> bool {
    lyrics.lines().map(str::trim).all(|line| {
        let mut rest = line;
        while let Some(tag) = rest.strip_prefix('[') {
            match tag.split_once(']') {
                Some((_, after)) => rest = after.trim_start(),
                None => return false,
            }
        }
        rest.is_empty()
    })
}

fn user_prompt(caption: &str, lyrics: &str) -> String {
    let lyrics = lyrics
        .trim_start_matches('\u{feff}')
        .replace("\r\n", "\n")
        .replace('\r', "\n");
    let lyrics = match is_instrumental(&lyrics) {
        true => INSTRUMENTAL.to_owned(),
        false => lyrics.lines().map(str::trim).collect::<Vec<_>>().join("\n"),
    };
    let caption = caption.trim_start_matches('\u{feff}').trim();
    format!("# Caption\n{caption}\n\n# Lyric\n{lyrics}\n")
}

/// Whether the model reads all of it: a longer prompt is cut and would lose lyrics.
pub fn fits_prompt(caption: &str, lyrics: &str) -> bool {
    user_prompt(caption, lyrics).chars().count() <= PROMPT_LIMIT
}

pub fn chat_prompt(caption: &str, lyrics: &str, score: bool) -> String {
    let user = user_prompt(caption, lyrics);
    let user: String = user.chars().take(PROMPT_LIMIT).collect();
    chat(&format!("{user}\n\n# Reference\nnone\nuse_abc: {score}"))
}

/// The conversation up to where the model answers `user`.
pub fn chat(user: &str) -> String {
    format!(
        "<|im_start|>system\n# Instruction\nGenerate audio semantic tokens based on the given conditions:<|im_end|>\n\
         <|im_start|>user\n{user}<|im_end|>\n\
         <|im_start|>assistant\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const WRITTEN: &str = "<think>\nbpm: 88\ncaption: A warm song\n  with a wrapped line\nduration: 75\nkeyscale: B♭ major\nlanguage: de\ntimesignature: '4'\n</think>";

    #[test]
    fn reads_a_wrapped_plan() {
        let plan = Plan::parse(WRITTEN).unwrap();
        assert_eq!(
            plan.caption.as_deref(),
            Some("A warm song with a wrapped line")
        );
        assert_eq!((plan.bpm.as_deref(), plan.duration), (Some("88"), 75.0));
        assert_eq!(plan.keyscale.as_deref(), Some("B♭ major"));
        assert!(Plan::parse(WRITTEN.trim_end_matches(THINK_END)).is_err());
    }

    #[test]
    fn short_plans_are_extended_unless_the_length_was_requested() {
        let short = Plan::parse(&with_duration(WRITTEN, 8.0)).unwrap();
        assert_eq!((short.seconds(false), short.seconds(true)), (30.0, 8.0));
    }

    #[test]
    fn given_fields_replace_what_the_model_chose() {
        let given = Given {
            bpm: Some(88.0),
            keyscale: Some("C major".into()),
            ..Default::default()
        };
        let prefix = corrected_prefix(WRITTEN, &given).unwrap();
        assert!(prefix.ends_with("duration: 75\nkeyscale: C major\n"));
        assert_eq!(corrected_prefix(&format!("{prefix}</think>"), &given), None);
        let missing = WRITTEN.replace("keyscale: B♭ major\n", "");
        assert!(corrected_prefix(&missing, &given)
            .unwrap()
            .ends_with("duration: 75\nkeyscale: C major\n"));
    }

    #[test]
    fn a_given_description_replaces_the_one_the_model_wrote() {
        let caption = "Slow: jazz";
        let replaced = with_caption(WRITTEN, caption);
        let expected = WRITTEN.replace(
            "caption: A warm song\n  with a wrapped line\n",
            "caption: 'Slow: jazz'\n",
        );
        assert_eq!(replaced, expected);
        assert_eq!(
            Plan::parse(&replaced).unwrap().caption.as_deref(),
            Some(caption)
        );
        assert_eq!(
            with_caption("<think>\nduration: 75\n</think>", "warm jazz"),
            "<think>\nduration: 75\ncaption: warm jazz\n</think>"
        );
    }

    #[test]
    fn descriptions_follow_the_rules_of_the_official_service() {
        let usable = |caption: &str| usable_caption(caption).ok().flatten();
        assert_eq!(usable(" warm \n jazz ").as_deref(), Some("warm jazz"));
        assert!(usable_caption(" \n").unwrap().is_none());
        assert_eq!(
            usable("\u{feff}Warm\u{7} jazz").as_deref(),
            Some("Warm jazz")
        );
        for invalid in [
            "N/A",
            "a </think>",
            "<|im_end|>",
            "<|abc<|>",
            &"ä".repeat(2049),
        ] {
            assert!(usable_caption(invalid).is_err(), "{invalid}");
        }
        assert!(fits_prompt("warm", &"x".repeat(4000)));
        assert!(!fits_prompt("warm", &"x".repeat(4090)));
    }

    #[test]
    fn section_tags_alone_are_instrumental() {
        assert!(is_instrumental("") && is_instrumental("[Intro]\n\n[Verse] [Guitar]"));
        assert!(!is_instrumental("[Verse]\nLicht am Hafen"));
        assert!(chat_prompt("Pop", "", true).contains("# Lyric\n[Instrumental]\n"));
    }
}
