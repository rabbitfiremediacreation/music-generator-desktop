//! Keeps folders of the user out of logs and test reports.

/// Longest message that is repeated.
const MAX_CHARS: usize = 300;

/// Folder names can contain spaces, so the end of a path is unknown. Everything from its start is cut.
/// Units such as `ms/step` are no paths.
pub(super) fn without_paths(message: &str) -> String {
    let mut words = Vec::new();
    for word in message.split_whitespace() {
        if word.contains(['/', '\\']) && !word.starts_with("ms/") {
            words.push("[...]");
            break;
        }
        words.push(word);
    }
    words.join(" ").chars().take(MAX_CHARS).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_from_the_start_of_a_path_is_cut() {
        for (message, expected) in [
            (
                "Cannot open /Users/me/My Songs/a.wav now",
                "Cannot open [...]",
            ),
            (r"Cannot open D:\Songs\a.wav", "Cannot open [...]"),
            ("3.8 s (80.8 ms/step) left", "3.8 s (80.8 ms/step) left"),
        ] {
            assert_eq!(without_paths(message), expected);
        }
        assert_eq!(without_paths(&"ä".repeat(400)).chars().count(), 300);
    }
}
