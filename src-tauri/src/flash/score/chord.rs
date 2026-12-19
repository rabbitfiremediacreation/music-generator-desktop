//! Chord names as pitches.

/// Semitones above the root for each chord type the app knows.
const TYPES: [(&str, &[u8]); 33] = [
    ("", &[0, 4, 7]),
    ("maj", &[0, 4, 7]),
    ("m", &[0, 3, 7]),
    ("min", &[0, 3, 7]),
    ("5", &[0, 7]),
    ("6", &[0, 4, 7, 9]),
    ("m6", &[0, 3, 7, 9]),
    ("7", &[0, 4, 7, 10]),
    ("m7", &[0, 3, 7, 10]),
    ("min7", &[0, 3, 7, 10]),
    ("maj7", &[0, 4, 7, 11]),
    ("M7", &[0, 4, 7, 11]),
    ("mmaj7", &[0, 3, 7, 11]),
    ("mMaj7", &[0, 3, 7, 11]),
    ("9", &[0, 4, 7, 10, 14]),
    ("m9", &[0, 3, 7, 10, 14]),
    ("maj9", &[0, 4, 7, 11, 14]),
    ("add9", &[0, 4, 7, 14]),
    ("madd9", &[0, 3, 7, 14]),
    ("11", &[0, 4, 7, 10, 14, 17]),
    ("m11", &[0, 3, 7, 10, 14, 17]),
    ("13", &[0, 4, 7, 10, 14, 21]),
    ("sus", &[0, 5, 7]),
    ("sus2", &[0, 2, 7]),
    ("sus4", &[0, 5, 7]),
    ("7sus4", &[0, 5, 7, 10]),
    ("dim", &[0, 3, 6]),
    ("dim7", &[0, 3, 6, 9]),
    ("m7b5", &[0, 3, 6, 10]),
    ("aug", &[0, 4, 8]),
    ("+", &[0, 4, 8]),
    ("7b9", &[0, 4, 7, 10, 13]),
    ("7#9", &[0, 4, 7, 10, 15]),
];

/// The name that asks for no chord.
pub(super) const SILENCE: &str = "N.C.";

pub(super) fn is_silence(name: &str) -> bool {
    matches!(name, SILENCE | "NC")
}

/// Root position from C3, with the bass note of a name such as `C/E` an octave below.
/// Silence has no pitches. `None` means an unknown name.
pub(super) fn pitches(name: &str) -> Option<Vec<u8>> {
    if is_silence(name) {
        return Some(Vec::new());
    }
    let (chord, bass) = match name.split_once('/') {
        Some((chord, bass)) => (chord, Some(bass)),
        None => (name, None),
    };
    let (root, quality) = pitch_class(chord)?;
    let (_, intervals) = TYPES.iter().find(|(known, _)| *known == quality)?;
    let mut pitches = Vec::new();
    if let Some(bass) = bass {
        let (bass, _) = pitch_class(bass).filter(|(_, rest)| rest.is_empty())?;
        pitches.push(36 + bass);
    }
    pitches.extend(intervals.iter().map(|interval| 48 + root + interval));
    Some(pitches)
}

/// The note at the start of the text as semitones above C, and the text after it.
fn pitch_class(text: &str) -> Option<(u8, &str)> {
    let natural = match text.chars().next()? {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = &text[1..];
    Some(if let Some(rest) = rest.strip_prefix('#') {
        ((natural + 1) % 12, rest)
    } else if let Some(rest) = rest.strip_prefix('b') {
        ((natural + 11) % 12, rest)
    } else {
        (natural, rest)
    })
}
