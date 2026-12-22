//! The user's own description inside the song plan, checked like the official service does.
use crate::text_budget::TextBudget;

pub(super) const MAX_CHARACTERS: usize = 2048;
/// Limit for description and lyrics in the form the model reads them.
const MAX_PROMPT_CHARACTERS: usize = 4096;
const PLACEHOLDERS: [&str; 3] = ["n/a", "none", "null"];

/// Control words of the model, such as `</think>` or `<|im_end|>`, would end the plan early.
fn has_marker(text: &str) -> bool {
    let closes = |(start, mark): (usize, &str)| {
        text[start + mark.len()..]
            .split_once('|')
            .is_some_and(|(_, after)| after.starts_with('>'))
    };
    text.contains("<think>") || text.contains("</think>") || text.match_indices("<|").any(closes)
}

/// Marks without a glyph, such as the byte order mark of a pasted file.
fn is_invisible(character: char) -> bool {
    character == '\u{feff}' || (character.is_control() && !character.is_whitespace())
}

/// One line without surplus spaces and invisible marks, or nothing for an empty description.
pub(super) fn normalized(caption: &str) -> Option<String> {
    let caption = caption.replace(is_invisible, "");
    let caption = caption.split_whitespace().collect::<Vec<_>>().join(" ");
    (!caption.is_empty()).then_some(caption)
}

/// Expects a normalized description.
pub(super) fn budget(caption: &str) -> TextBudget {
    TextBudget::characters(&[caption], MAX_CHARACTERS)
}

pub(super) fn is_valid(caption: &str) -> bool {
    normalized(caption).is_none_or(|caption| {
        !budget(&caption).exceeded()
            && !PLACEHOLDERS.contains(&caption.to_lowercase().as_str())
            && !has_marker(&caption)
    })
}

/// Room for the description when it also replaces the one the model reads first.
/// The engines drop the spaces around every line of the lyrics.
pub(super) fn prompt_budget(caption: &str, lyrics: &str) -> TextBudget {
    let lines: Vec<_> = lyrics.trim().lines().map(str::trim).collect();
    let lyrics = match lines.as_slice() {
        [] => "[Instrumental]".into(),
        lines => lines.join("\n"),
    };
    let prompt = format!("# Caption\n{caption}\n\n# Lyric\n{lyrics}\n");
    TextBudget::characters(&[&prompt], MAX_PROMPT_CHARACTERS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captions_follow_the_rules_of_the_service() {
        assert_eq!(normalized(" warm \n\t jazz ").as_deref(), Some("warm jazz"));
        assert_eq!(normalized(" \n "), None);
        assert_eq!(
            normalized("\u{feff}Warm\u{7} jazz").as_deref(),
            Some("Warm jazz")
        );
        for valid in ["", "warm jazz", "none of it", "a <| b", &"ä".repeat(2048)] {
            assert!(is_valid(valid));
        }
        for invalid in [
            "N/A",
            " none ",
            "NULL",
            "a </think> b",
            "<think>",
            "a <|im_end|>",
            "<|abc<|>",
            "\u{feff}none",
            &"ä".repeat(2049),
        ] {
            assert!(!is_valid(invalid), "{invalid}");
        }
    }

    #[test]
    fn caption_and_lyrics_share_the_limit_of_the_prompt() {
        let fits = |caption: &str, lyrics: &str| !prompt_budget(caption, lyrics).exceeded();
        let frame = "# Caption\n\n\n# Lyric\n\n".chars().count();
        assert!(fits("ab", &"x".repeat(4096 - frame - 2)));
        assert!(!fits("abc", &"x".repeat(4096 - frame - 2)));
        let indented = format!("a\n{}b \r\nc", " ".repeat(4096));
        assert!(fits("ab", &indented));
    }
}
