//! The user's own description inside the song plan, checked like the official service does.
const MAX_CHARACTERS: usize = 2048;
/// Limit for description and lyrics in the form the model reads them.
const MAX_PROMPT_CHARACTERS: usize = 4096;
const PLACEHOLDERS: [&str; 3] = ["n/a", "none", "null"];

/// Control words of the model, such as `</think>` or `<|im_end|>`, would end the plan early.
fn has_marker(text: &str) -> bool {
    let closes = |rest: &str| {
        rest.split_once('|')
            .is_some_and(|(_, after)| after.starts_with('>'))
    };
    text.contains("<think>") || text.contains("</think>") || text.split("<|").skip(1).any(closes)
}

/// One line without surplus spaces, or nothing for an empty description.
pub(super) fn normalized(caption: &str) -> Option<String> {
    let caption = caption.split_whitespace().collect::<Vec<_>>().join(" ");
    (!caption.is_empty()).then_some(caption)
}

pub(super) fn is_valid(caption: &str) -> bool {
    normalized(caption).is_none_or(|caption| {
        caption.chars().count() <= MAX_CHARACTERS
            && !PLACEHOLDERS.contains(&caption.to_lowercase().as_str())
            && !has_marker(&caption)
    })
}

/// Whether the description still fits when it also replaces the one the model reads first.
pub(super) fn fits_prompt(caption: &str, lyrics: &str) -> bool {
    let lyrics = match lyrics.trim() {
        "" => "[Instrumental]",
        lyrics => lyrics,
    };
    let prompt = format!("# Caption\n{caption}\n\n# Lyric\n{lyrics}\n");
    prompt.chars().count() <= MAX_PROMPT_CHARACTERS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captions_follow_the_rules_of_the_service() {
        assert_eq!(normalized(" warm \n\t jazz ").as_deref(), Some("warm jazz"));
        assert_eq!(normalized(" \n "), None);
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
            &"ä".repeat(2049),
        ] {
            assert!(!is_valid(invalid), "{invalid}");
        }
    }

    #[test]
    fn caption_and_lyrics_share_the_limit_of_the_prompt() {
        let frame = "# Caption\n\n\n# Lyric\n\n".chars().count();
        assert!(fits_prompt("ab", &"x".repeat(4096 - frame - 2)));
        assert!(!fits_prompt("abc", &"x".repeat(4096 - frame - 2)));
    }
}
