//! Finds the style of a song in the words it was requested with. The genre named first wins, so
//! "trip hop with pop vocals" counts as hip-hop. Words are written as `words` turns them out.
use super::Style;
use crate::types::Song;
use std::cmp::Reverse;

/// Genre names in the languages of the app. Most genres keep their English names everywhere.
#[rustfmt::skip]
const KEYWORDS: [(Style, &[&str]); 5] = [
    (Style::Pop, &[
        "pop", "synthpop", "synth pop", "electropop", "electro pop", "dance pop", "k pop", "j pop",
        "schlager", "europop", "поп", "ポップ", "流行",
    ]),
    (Style::Electronic, &[
        "electronic", "electronica", "electro", "edm", "techno", "house", "trance", "dubstep",
        "drum and bass", "drum n bass", "dnb", "hardtekk", "hardcore techno", "hardstyle", "gabber",
        "club", "dance", "rave", "synthwave", "elektronisch", "elektro", "electrónica",
        "électronique", "elettronica", "eletrônica", "elektronik", "elektroniczna", "elektronika",
        "электронная", "электроника", "техно", "електронна", "електроніка", "テクノ", "エレクトロ",
        "电子", "电音",
    ]),
    (Style::Rock, &[
        "rock", "punk", "deutschpunk", "metal", "grunge", "hardcore", "ska", "emo", "métal", "рок",
        "панк", "метал", "ロック", "パンク", "メタル", "摇滚", "朋克", "金属",
    ]),
    (Style::HipHop, &[
        "hip hop", "hiphop", "rap", "trap", "boom bap", "trip hop", "triphop", "drill", "grime",
        "lo fi", "lofi", "хип хоп", "рэп", "хіп хоп", "реп", "ヒップホップ", "ラップ", "嘻哈", "说唱",
    ]),
    (Style::Acoustic, &[
        "acoustic", "unplugged", "folk", "singer songwriter", "country", "bluegrass", "classical",
        "orchestral", "chamber", "akustisch", "akustik", "volksmusik", "klassik", "kammermusik",
        "liedermacher", "streichmusik", "acústico", "acústica", "acoustique", "acustico",
        "acustica", "akustyczny", "akustyczna", "акустика", "акустический", "акустичний", "фолк",
        "アコースティック", "フォーク", "原声", "民谣",
    ]),
];

impl Style {
    /// The style that the style, prompt and caption of `song` name first, or `Neutral`.
    pub(crate) fn of(song: &Song) -> Self {
        let field = |name: &str| song.params[name].as_str().unwrap_or_default();
        Self::detect(&[field("style"), field("prompt"), &song.caption].join(" "))
    }

    /// The style whose genre comes first in `text`. Of two genres at the same place the longer
    /// one wins, so "electro pop" counts as pop.
    pub(crate) fn detect(text: &str) -> Self {
        let text = words(text);
        KEYWORDS
            .iter()
            .flat_map(|(style, keywords)| keywords.iter().map(move |keyword| (*style, *keyword)))
            .filter_map(|(style, keyword)| {
                Some((find(&text, keyword)?, Reverse(keyword.len()), style))
            })
            .min_by_key(|&(place, longer, _)| (place, longer))
            .map_or(Self::Neutral, |(_, _, style)| style)
    }
}

/// Lowercase words separated by single spaces, so that "Hip-Hop" and "hip hop" read the same.
fn words(text: &str) -> String {
    text.to_lowercase()
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Where `keyword` first stands as a whole word in `text`. Scripts without spaces between
/// words, such as Chinese and Japanese, match anywhere.
fn find(text: &str, keyword: &str) -> Option<usize> {
    text.match_indices(keyword)
        .find(|&(place, _)| {
            let before = text[..place].chars().next_back();
            let after = text[place + keyword.len()..].chars().next();
            !joined(before, keyword.chars().next()) && !joined(keyword.chars().next_back(), after)
        })
        .map(|(place, _)| place)
}

/// Whether two neighbouring letters belong to the same word of a script with spaces.
fn joined(first: Option<char>, second: Option<char>) -> bool {
    let spaced = |letter: Option<char>| {
        letter.is_some_and(|letter| letter.is_alphanumeric() && letter < '\u{2E80}')
    };
    spaced(first) && spaced(second)
}
