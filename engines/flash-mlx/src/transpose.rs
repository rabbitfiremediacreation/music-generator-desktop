//! Move an ABC score as the official `acemusic/cover/transpose.py` does. To another key: the
//! K: field, every note of every voice and the chord names, spelled in the new key. Or by
//! octaves: only the notes of the sung voice.

use regex::{Captures, Regex};
use std::{collections::HashMap, sync::LazyLock};

/// Tokens in a line of music. Quoted chord names and annotations, decorations and inline
/// fields come first, so that their letters are not read as notes.
static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    let pattern = concat!(
        r#"(?P<quote>"[^"]*")|(?P<deco>![^!\n]*!|\+[^+\n]*\+)"#,
        r"|\[(?P<field>[A-Za-z]):(?P<value>[^\]\n]*)\]",
        r"|(?P<bar>\|)|(?P<acc>\^\^|__|\^|_|=)?(?P<letter>[A-Ga-g])(?P<marks>[,']*)",
    );
    Regex::new(pattern).expect("a valid pattern")
});
static FIELD: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Za-z]):(.*)$").expect("a valid pattern"));
static VOICE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*V:\s*(\S+)(.*)$").expect("a valid pattern"));
static KEY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?s)^\s*([A-G])([#b]?)\s*([A-Za-z]*)(.*)$").expect("a valid pattern")
});

const LETTERS: [char; 7] = ['C', 'D', 'E', 'F', 'G', 'A', 'B'];
const NATURAL: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
const BY_FIFTHS: [char; 7] = ['F', 'C', 'G', 'D', 'A', 'E', 'B'];

fn index(letter: char) -> i32 {
    LETTERS
        .iter()
        .position(|known| *known == letter)
        .unwrap_or(0) as i32
}

fn natural(letter: char) -> i32 {
    NATURAL[index(letter) as usize]
}

fn letter_at(index: i32) -> char {
    LETTERS[index.rem_euclid(7) as usize]
}

/// Fifths of a mode's tonic relative to its major key.
fn mode_fifths(mode: &str) -> i32 {
    let known = |name: &str| match name {
        "" | "maj" | "major" | "ion" => Some(0),
        "m" | "min" | "minor" | "aeo" => Some(-3),
        "dor" => Some(-2),
        "phr" => Some(-4),
        "lyd" => Some(1),
        "mix" => Some(-1),
        "loc" => Some(-5),
        _ => None,
    };
    let name = mode.to_lowercase();
    let short: String = name.chars().take(3).collect();
    known(&name).or_else(|| known(&short)).unwrap_or(0)
}

fn sharps_or_flats(amount: i32) -> String {
    let sign = if amount > 0 { "#" } else { "b" };
    sign.repeat(amount.unsigned_abs() as usize)
}

/// A key signature read from a K: value. Values such as `none` have no tonic to rename.
#[derive(Clone)]
struct Key {
    tonic: Option<(String, i32)>,
    mode: String,
    rest: String,
    fifths: i32,
}

impl Key {
    fn new(value: &str) -> Self {
        let Some(found) = KEY.captures(value) else {
            return Self {
                tonic: None,
                mode: String::new(),
                rest: value.to_owned(),
                fifths: 0,
            };
        };
        let letter = found[1].chars().next().unwrap_or('C');
        let accidental = match &found[2] {
            "#" => 1,
            "b" => -1,
            _ => 0,
        };
        let position = BY_FIFTHS.iter().position(|known| *known == letter);
        let tonic_fifths = position.unwrap_or(1) as i32 - 1 + 7 * accidental;
        Self {
            tonic: Some((format!("{}{}", &found[1], &found[2]), tonic_fifths)),
            mode: found[3].to_owned(),
            rest: found[4].to_owned(),
            fifths: tonic_fifths + mode_fifths(&found[3]),
        }
    }

    /// Accidental the key signature sets for a letter.
    fn signature(&self, letter: char) -> i32 {
        let (order, sign): (Vec<char>, i32) = match self.fifths >= 0 {
            true => (BY_FIFTHS.to_vec(), 1),
            false => (BY_FIFTHS.iter().rev().copied().collect(), -1),
        };
        let set = &order[..self.fifths.unsigned_abs().min(7) as usize];
        if set.contains(&letter) {
            sign
        } else {
            0
        }
    }

    /// This key some semitones higher, spelled with at most six sharps or five flats.
    fn moved(&self, semitones: i32) -> Self {
        let Some((_, tonic_fifths)) = &self.tonic else {
            return Self {
                fifths: 0,
                ..self.clone()
            };
        };
        let mode = self.fifths - tonic_fifths;
        let fifths = (self.fifths + 7 * semitones + 5).rem_euclid(12) - 5;
        let tonic_fifths = fifths - mode;
        let letter = BY_FIFTHS[(tonic_fifths + 1).rem_euclid(7) as usize];
        let accidental = (tonic_fifths + 1).div_euclid(7);
        Self {
            tonic: Some((
                format!("{letter}{}", sharps_or_flats(accidental)),
                tonic_fifths,
            )),
            mode: self.mode.clone(),
            rest: self.rest.clone(),
            fifths,
        }
    }

    fn value(&self) -> String {
        match &self.tonic {
            Some((tonic, _)) => format!("{tonic}{}{}", self.mode, self.rest),
            None => self.rest.clone(),
        }
    }

    fn letter(&self) -> Option<char> {
        self.tonic
            .as_ref()
            .and_then(|(tonic, _)| tonic.chars().next())
    }
}

/// A key change with the letter names it moves every note by.
#[derive(Clone)]
struct Change {
    old: Key,
    new: Key,
    steps: i32,
}

impl Change {
    fn new(old: Key, semitones: i32) -> Self {
        let new = old.moved(semitones);
        let steps = steps(&old, &new, semitones);
        Self { old, new, steps }
    }
}

/// Letter names moved by the transposition, in the direction and size of the semitones.
fn steps(old: &Key, new: &Key, semitones: i32) -> i32 {
    let (Some(from), Some(to)) = (old.letter(), new.letter()) else {
        return round_half_even(f64::from(semitones) * 7.0 / 12.0);
    };
    let difference = (index(to) - index(from)).rem_euclid(7);
    let octaves = semitones.div_euclid(12);
    let distance = |steps: i32| (f64::from(steps) * 12.0 / 7.0 - f64::from(semitones)).abs();
    let mut best = difference + 7 * (octaves - 1);
    for candidate in [difference + 7 * octaves, difference + 7 * (octaves + 1)] {
        if distance(candidate) < distance(best) {
            best = candidate;
        }
    }
    best
}

fn round_half_even(value: f64) -> i32 {
    let floor = value.floor();
    let fraction = value - floor;
    let rounded = if fraction > 0.5 {
        floor + 1.0
    } else if fraction == 0.5 {
        floor + floor.rem_euclid(2.0)
    } else {
        floor
    };
    rounded as i32
}

/// Octave of a note relative to the uppercase (middle) octave.
fn height(letter: char, marks: &str) -> i32 {
    let count = |mark: char| marks.chars().filter(|found| *found == mark).count() as i32;
    i32::from(letter.is_lowercase()) + count('\'') - count(',')
}

fn spell(letter: char, height: i32) -> String {
    match height >= 1 {
        true => format!(
            "{}{}",
            letter.to_ascii_lowercase(),
            "'".repeat(height as usize - 1)
        ),
        false => format!("{letter}{}", ",".repeat(-height as usize)),
    }
}

fn accidental_mark(accidental: i32) -> &'static str {
    match accidental {
        2 => "^^",
        1 => "^",
        0 => "=",
        -1 => "_",
        _ => "__",
    }
}

/// A chord name such as "Bb", "F#m7" or "C/E" in the new key; annotations are left alone.
fn move_chord(name: &str, semitones: i32, steps: i32) -> String {
    let text = &name[1..name.len() - 1];
    if text.is_empty() || text.starts_with(['^', '_', '<', '>', '@']) {
        return name.to_owned();
    }
    let mut moved = String::new();
    let mut characters = text.chars().peekable();
    let mut at_root = true;
    while let Some(character) = characters.next() {
        if !(at_root && ('A'..='G').contains(&character)) {
            at_root = character == '/';
            moved.push(character);
            continue;
        }
        at_root = false;
        let sign = characters.next_if(|next| matches!(next, '#' | 'b'));
        let accidental = match sign {
            Some('#') => 1,
            Some('b') => -1,
            _ => 0,
        };
        let pitch = natural(character) + accidental + semitones;
        let new = letter_at(index(character) + steps);
        let shift = (pitch - natural(new) + 6).rem_euclid(12) - 6;
        if shift.abs() > 2 {
            moved.push(character);
            moved.extend(sign);
        } else {
            moved.push(new);
            moved.push_str(&sharps_or_flats(shift));
        }
    }
    format!("\"{moved}\"")
}

/// The voice with the sung melody: one named like a vocal, else the first. `None` when the
/// score declares no voices, so that all of it is sung.
fn vocal_voice(abc: &str) -> Option<&str> {
    let voices = || abc.lines().filter_map(|line| VOICE.captures(line));
    let is_vocal = |voice: &Captures| {
        let name = format!("{}{}", &voice[1], &voice[2]).to_lowercase();
        name.contains("vocal") || name.contains("voice")
    };
    let voice = voices().find(is_vocal).or_else(|| voices().next())?;
    voice.get(1).map(|name| name.as_str())
}

/// Music and the comment behind it.
fn split_comment(line: &str) -> (&str, &str) {
    line.split_at(line.find('%').unwrap_or(line.len()))
}

/// Each line with whether it is music and the voice it belongs to.
fn lines_by_voice(abc: &str) -> Vec<(&str, bool, Option<&str>)> {
    let voice_of = |line| VOICE.captures(line).and_then(|found| found.get(1));
    let first = abc.lines().find_map(voice_of).map(|voice| voice.as_str());
    let (mut current, mut in_body) = (None, false);
    abc.split('\n')
        .map(|line| {
            if let Some(voice) = voice_of(line) {
                current = Some(voice.as_str());
                return (line, false, current);
            }
            let Some(field) = FIELD.captures(line).filter(|_| !line.starts_with('|')) else {
                return (line, in_body, current);
            };
            if &field[1] == "K" && !in_body {
                // Notes before the first V: line in the body belong to the first voice.
                in_body = true;
                current = first;
            }
            (line, false, current)
        })
        .collect()
}

/// Accidentals set earlier in a bar, by letter and octave.
type Bar = HashMap<(char, i32), i32>;

fn transpose_music(body: &str, semitones: i32, change: &mut Change) -> String {
    let (mut read, mut wrote) = (Bar::new(), Bar::new());
    let moved = TOKEN.replace_all(body, |found: &Captures| {
        if let Some(quote) = found.name("quote") {
            return move_chord(quote.as_str(), semitones, change.steps);
        }
        if let Some(field) = found.name("field") {
            if field.as_str() != "K" {
                return found[0].to_owned();
            }
            *change = Change::new(Key::new(&found["value"]), semitones);
            read.clear();
            wrote.clear();
            return format!("[K:{}]", change.new.value());
        }
        let Some(letter) = found.name("letter") else {
            if found.name("bar").is_some() {
                read.clear();
                wrote.clear();
            }
            return found[0].to_owned();
        };
        let written = letter.as_str().chars().next().unwrap_or('C');
        let letter = written.to_ascii_uppercase();
        let octave = height(
            written,
            found.name("marks").map_or("", |marks| marks.as_str()),
        );
        // The sounding pitch: an explicit accidental, else one set earlier in the bar, else the key.
        if let Some(mark) = found.name("acc") {
            let accidental = match mark.as_str() {
                "^^" => 2,
                "^" => 1,
                "=" => 0,
                "_" => -1,
                _ => -2,
            };
            read.insert((letter, octave), accidental);
        }
        let accidental = *read
            .get(&(letter, octave))
            .unwrap_or(&change.old.signature(letter));
        let pitch = 12 * octave + natural(letter) + accidental + semitones;
        // Spell it on the letter the key change moves this letter to.
        let position = index(letter) + 7 * octave + change.steps;
        let place = |position: i32| {
            let (letter, octave) = (letter_at(position), position.div_euclid(7));
            (letter, octave, pitch - 12 * octave - natural(letter))
        };
        let mut note = place(position);
        if note.2.abs() >= 2 {
            // A single accidental on a neighbouring letter reads better than a double one.
            let near = (position - 1..position + 2).map(place);
            note = near
                .into_iter()
                .find(|near| near.2.abs() <= 1)
                .unwrap_or(note);
        }
        let (new_letter, new_octave, new_accidental) = note;
        let implied = *wrote
            .get(&(new_letter, new_octave))
            .unwrap_or(&change.new.signature(new_letter));
        let mut text = String::new();
        if new_accidental != implied {
            text.push_str(accidental_mark(new_accidental));
            wrote.insert((new_letter, new_octave), new_accidental);
        }
        text + &spell(new_letter, new_octave)
    });
    moved.into_owned()
}

/// The whole score some semitones higher (negative is lower), in the matching key.
pub fn transpose(abc: &str, semitones: i32) -> String {
    if semitones == 0 {
        return abc.to_owned();
    }
    let mut current = Change::new(Key::new("C"), semitones);
    // Each voice keeps the key it last read.
    let mut voices: HashMap<Option<&str>, Change> = HashMap::new();
    let lines = lines_by_voice(abc).into_iter().map(|(line, music, voice)| {
        let key = FIELD
            .captures(line)
            .filter(|field| &field[1] == "K" && !line.starts_with('|'));
        if let Some(field) = key {
            current = Change::new(Key::new(&field[2]), semitones);
            voices.clear();
            return format!("K:{}", current.new.value());
        }
        if !music {
            return line.to_owned();
        }
        let change = voices.entry(voice).or_insert_with(|| current.clone());
        let (body, comment) = split_comment(line);
        transpose_music(body, semitones, change) + comment
    });
    lines.collect::<Vec<_>>().join("\n")
}

/// The score with its sung voice some octaves higher (negative is lower). Other voices stay.
pub fn shift_vocal(abc: &str, octaves: i32) -> String {
    if octaves == 0 {
        return abc.to_owned();
    }
    let vocal = vocal_voice(abc);
    let lines = lines_by_voice(abc).into_iter().map(|(line, music, voice)| {
        if !music || (vocal.is_some() && voice != vocal) {
            return line.to_owned();
        }
        let (body, comment) = split_comment(line);
        let moved = TOKEN.replace_all(body, |found: &Captures| {
            let part = |name| found.name(name).map_or("", |part| part.as_str());
            let Some(letter) = part("letter").chars().next() else {
                return found[0].to_owned();
            };
            let height = height(letter, part("marks")) + octaves;
            part("acc").to_owned() + &spell(letter.to_ascii_uppercase(), height)
        });
        moved.into_owned() + comment
    });
    lines.collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Scores moved by the official implementation, see `tests/transpose.py`.
    fn compare(recorded: &str, move_by: fn(&str, i32) -> String) {
        let cases: Vec<(String, i32, String)> = serde_json::from_str(recorded).unwrap();
        assert!(cases.len() > 20);
        for (score, amount, expected) in cases {
            assert_eq!(move_by(&score, amount), expected, "{amount}: {score}");
        }
    }

    #[test]
    fn scores_move_as_in_the_official_runtime() {
        compare(include_str!("../tests/transpose.json"), transpose);
    }

    #[test]
    fn the_sung_voice_moves_as_in_the_official_runtime() {
        compare(include_str!("../tests/shift_vocal.json"), shift_vocal);
    }
}
