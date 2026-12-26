//! Names for files that leave the app, valid on every supported system.
use crate::{db::Database, error::Result, types::Song};
use rusqlite::OptionalExtension;

/// Longest title in a filename of its own.
const TITLE: usize = 80;
/// Longest title or track name in a filename that joins several of them.
pub(crate) const PART: usize = 48;
const FORBIDDEN: &str = "\\/:*?\"<>|";
const RESERVED: [&str; 4] = ["CON", "PRN", "AUX", "NUL"];

/// Replace every character that Windows, macOS or Linux rejects in a filename.
pub(super) fn replace_forbidden(name: &str) -> String {
    name.replace(|ch: char| ch.is_control() || FORBIDDEN.contains(ch), "_")
}

/// Turn a title into a filename without extension; `None` if nothing readable is left.
///
/// Keeps at most `limit` characters, and fewer when they need more than two bytes on average,
/// because filesystems limit names to 255 bytes.
pub(crate) fn file_name(title: &str, limit: usize) -> Option<String> {
    let ends = |ch: char| ch.is_whitespace() || ch == '.' || ch == '_';
    let name = replace_forbidden(title);
    let name = name.trim_matches(ends);
    let length = name
        .char_indices()
        .map(|(start, ch)| start + ch.len_utf8())
        .take(limit)
        .take_while(|end| *end <= limit * 2)
        .last()?;
    let name = name[..length].trim_end_matches(ends);
    Some(if is_reserved(name) {
        format!("_{name}")
    } else {
        name.into()
    })
}

/// Windows reserves device names such as `AUX`, also when an extension follows.
fn is_reserved(name: &str) -> bool {
    let device = name.split('.').next().unwrap_or(name).trim_end();
    let device = device.to_ascii_uppercase();
    let port = device
        .strip_prefix("COM")
        .or_else(|| device.strip_prefix("LPT"));
    RESERVED.contains(&device.as_str())
        || port.is_some_and(|port| matches!(port.as_bytes(), [b'1'..=b'9']))
}

/// Name a file after a title of any length and content.
pub(crate) fn clean(title: &str) -> String {
    file_name(title, TITLE).unwrap_or_else(|| "Song".into())
}

/// Append the letter that tells the versions of a song apart.
pub(crate) fn versioned(title: String, letter: &str) -> String {
    if letter.is_empty() {
        title
    } else {
        format!("{title} {letter}")
    }
}

/// Name a song after its title, or its description without one, and its version.
pub(super) fn song(song: &Song) -> String {
    let title = song
        .title
        .as_deref()
        .filter(|title| !title.trim().is_empty());
    versioned(clean(title.unwrap_or(&song.caption)), &song.letter)
}

/// Name an archive after its library folder, or after the app when it spans the library.
pub(super) fn folder(db: &Database, id: Option<&str>) -> Result<String> {
    let name: Option<String> = db
        .lock()
        .query_row("SELECT name FROM folders WHERE id=?1", [id], |row| {
            row.get(0)
        })
        .optional()?;
    Ok(name
        .and_then(|name| file_name(&name, TITLE))
        .unwrap_or_else(|| "Music Generator".into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_become_portable_filenames() {
        for (title, expected) in [
            ("Don't Stop (Live)", "Don't Stop (Live)"),
            ("Grüße 雨 🔥", "Grüße 雨 🔥"),
            ("AC/DC: \"Night\"\nRide?", "AC_DC_ _Night__Ride"),
            (" ..Rain. . ", "Rain"),
            ("Aux", "_Aux"),
            ("com1. Remix", "_com1. Remix"),
            ("Company", "Company"),
            ("???", "Song"),
            ("", "Song"),
        ] {
            assert_eq!(clean(title), expected, "{title:?}");
        }
    }

    #[test]
    fn long_titles_fit_the_limits_of_every_filesystem() {
        assert_eq!(clean(&"a".repeat(200)), "a".repeat(80));
        assert_eq!(clean(&"雨".repeat(200)), "雨".repeat(53));
        assert_eq!(file_name("Rain and more", 5).as_deref(), Some("Rain"));
        assert_eq!(versioned(clean(&"a".repeat(200)), "B").len(), 82);
    }
}
