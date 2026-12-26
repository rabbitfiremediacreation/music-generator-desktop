//! What the app already knows about a song of its own library.
use super::{import::Known, origin::Origin};
use crate::types::Song;

/// Describe a recording with the request and the measured facts of its song.
pub(super) fn known(song: &Song) -> Known {
    let title = song.title.as_deref().unwrap_or_default().trim();
    let instrumental = song.is_instrumental();
    let sung = |text: String| if instrumental { String::new() } else { text };
    Known {
        name: if title.is_empty() {
            song.caption.clone()
        } else {
            title.into()
        },
        caption: song.caption.clone(),
        lyrics: sung(lyrics(song)),
        language: sung(language(song)),
        bpm: song.bpm().unwrap_or_default().round() as u32,
        key: text(song, "keyscale").unwrap_or_default().into(),
        origin: Some(Origin::of(song)),
    }
}

fn text<'a>(song: &'a Song, field: &str) -> Option<&'a str> {
    song.facts()
        .filter_map(|place| place[field].as_str())
        .map(str::trim)
        .find(|text| !text.is_empty())
}

/// The lyrics of the user, or those the language model wrote for this take.
fn lyrics(song: &Song) -> String {
    let written = song.lyrics.as_deref().map(str::trim);
    written
        .filter(|lyrics| !lyrics.is_empty())
        .or_else(|| text(song, "lyrics"))
        .unwrap_or_default()
        .into()
}

fn language(song: &Song) -> String {
    let code = text(song, "vocal_language").or_else(|| text(song, "language"));
    code.filter(|code| code.len() == 2)
        .unwrap_or_default()
        .into()
}
