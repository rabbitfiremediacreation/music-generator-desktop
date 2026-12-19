//! Write a description into a plan the way PyYAML's `safe_dump` does, whose output the model
//! was trained on: the same quotes and the same line breaks.

use regex::Regex;
use std::sync::LazyLock;

/// A line ends at the first space past this column.
const WIDTH: usize = 80;
const INDENT: &str = "  ";

/// Texts YAML 1.1 reads as something else than text.
static OTHER_TYPE: LazyLock<Regex> = LazyLock::new(|| {
    let pattern = concat!(
        r"^(?:yes|Yes|YES|no|No|NO|true|True|TRUE|false|False|FALSE|on|On|ON|off|Off|OFF",
        r"|~|null|Null|NULL|<<|=",
        r"|[-+]?0b[01_]+|[-+]?0[0-7_]+|[-+]?(?:0|[1-9][0-9_]*)|[-+]?0x[0-9a-fA-F_]+",
        r"|[-+]?[1-9][0-9_]*(?::[0-5]?[0-9])+",
        r"|[-+]?[0-9][0-9_]*\.[0-9_]*(?:[eE][-+][0-9]+)?|\.[0-9][0-9_]*(?:[eE][-+][0-9]+)?",
        r"|[-+]?[0-9][0-9_]*(?::[0-5]?[0-9])+\.[0-9_]*|[-+]?\.(?:inf|Inf|INF)|\.(?:nan|NaN|NAN)",
        r"|[0-9]{4}-[0-9]{2}-[0-9]{2}",
        r"|[0-9]{4}-[0-9][0-9]?-[0-9][0-9]?(?:[Tt]|[ \t]+)[0-9][0-9]?:[0-9]{2}:[0-9]{2}",
        r"(?:\.[0-9]*)?(?:[ \t]*(?:Z|[-+][0-9][0-9]?(?::[0-9]{2})?))?)$",
    );
    Regex::new(pattern).expect("a valid pattern")
});

/// Whether the text means itself without quotes.
fn is_plain(text: &str) -> bool {
    let reserved = text.starts_with(|first| "#,[]{}&*!|>'\"%@`".contains(first))
        || text.starts_with("---")
        || text.starts_with("...")
        || ["-", "?", ":"].contains(&text)
        || ["- ", "? ", ": "].iter().any(|mark| text.starts_with(mark));
    let structured = text.contains(": ") || text.ends_with(':') || text.contains(" #");
    !reserved && !structured && !OTHER_TYPE.is_match(text)
}

/// `name: text` without the final line break. `text` is one line of printable characters with
/// single spaces between its words.
pub fn entry(name: &str, text: &str) -> String {
    let quote = if is_plain(text) { "" } else { "'" };
    let mut entry = format!("{name}: {quote}");
    let mut column = entry.chars().count();
    for (index, word) in text.split(' ').enumerate() {
        if index > 0 && column > WIDTH {
            entry.push('\n');
            entry.push_str(INDENT);
            column = INDENT.len();
        } else if index > 0 {
            entry.push(' ');
            column += 1;
        }
        let word = match quote {
            "" => word.to_owned(),
            _ => word.replace('\'', "''"),
        };
        column += word.chars().count();
        entry.push_str(&word);
    }
    entry + quote
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Entries written by PyYAML, see `tests/captions.py`.
    #[test]
    fn descriptions_are_written_as_by_the_official_runtime() {
        let cases: Vec<(String, String)> =
            serde_json::from_str(include_str!("../tests/captions.json")).unwrap();
        assert!(cases.len() > 40);
        for (text, expected) in cases {
            assert_eq!(entry("caption", &text), expected);
        }
    }
}
