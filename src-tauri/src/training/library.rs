//! What the app already knows about a song of its own library.
use super::{import::Known, origin::Origin};
use crate::types::Song;
use serde_json::Value;

const FASTEST_BPM: f64 = 300.0;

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
        bpm: bpm(song),
        key: text(song, "keyscale").unwrap_or_default().into(),
        origin: Some(Origin::of(song)),
    }
}

/// Where facts about a song are kept: first the finished take, then what was asked for.
fn places(song: &Song) -> impl Iterator<Item = &Value> {
    song.result_meta
        .iter()
        .chain([&song.params, &song.params["flash"]])
}

fn text<'a>(song: &'a Song, field: &str) -> Option<&'a str> {
    places(song)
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

fn bpm(song: &Song) -> u32 {
    places(song)
        .filter_map(|place| place["bpm"].as_f64())
        .find(|bpm| (1.0..=FASTEST_BPM).contains(bpm))
        .unwrap_or_default()
        .round() as u32
}
