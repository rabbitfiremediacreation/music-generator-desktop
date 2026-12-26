//! The vocal line of a score with its chords, written as ABC for a sheet of music.

use super::{key::Key, reader::semitones, Metre, Note, Score, WHOLE};
use serde::Serialize;

const VOCAL_VOICE: &str = "Vocal";
const BARS_PER_LINE: usize = 4;
/// More notes and rests than this do not fit side by side on a line.
const SYMBOLS_PER_LINE: usize = 30;
/// From this median pitch on, a voice fits the staff at the pitch it sounds.
const HIGH_VOICE: u8 = 65;
const OCTAVE: u8 = 12;

#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct LeadSheet {
    pub key: String,
    /// Quarter notes per minute.
    pub tempo: f64,
    pub metre: String,
    pub clef: &'static str,
    pub sections: Vec<LeadSection>,
}

/// Music before the first named section has an empty name.
#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct LeadSection {
    pub name: String,
    /// Lines of ABC with an eighth note as unit.
    pub lines: Vec<String>,
}

/// A bar in ABC, with the number of its notes and rests.
struct Bar {
    text: String,
    symbols: usize,
}

impl Score {
    /// `None` if nobody sings, or if a length needs more than notes, dots and ties.
    pub fn lead_sheet(&self) -> Option<LeadSheet> {
        let voice = self.voices.iter().find(|voice| voice.name == VOCAL_VOICE)?;
        let mut pitches: Vec<u8> = voice.notes.iter().map(|note| note.pitch).collect();
        pitches.sort_unstable();
        // The model writes the voice an octave higher than it sounds, as the clef with an 8 does.
        let is_high = pitches.get(pitches.len() / 2)?.saturating_sub(OCTAVE) >= HIGH_VOICE;
        let (clef, lowered) = if is_high {
            ("treble", OCTAVE)
        } else {
            ("treble-8", 0)
        };
        let starts = (0..self.end()).step_by(self.metre.bar_ticks() as usize);
        let bars = starts
            .map(|start| self.bar(&voice.notes, start, lowered))
            .collect::<Option<Vec<_>>>()?;
        let mut names = vec![("", 0)];
        names.extend(self.sections.iter().map(|section| {
            let first = section.first_bar as usize;
            (section.name.as_str(), first.min(bars.len()))
        }));
        let ends = names.iter().skip(1).map(|(_, first)| *first);
        let ends = ends.chain([bars.len()]);
        let sections = names.iter().zip(ends);
        Some(LeadSheet {
            key: self.key.name(),
            tempo: self.quarters_per_minute,
            metre: format!("{}/{}", self.metre.beats, self.metre.unit),
            clef,
            sections: sections
                .filter(|((_, first), end)| first < end)
                .map(|((name, first), end)| LeadSection {
                    name: (*name).to_owned(),
                    lines: lines(&bars[*first..end]),
                })
                .collect(),
        })
    }

    /// Notes are split at bar lines, at chords, and where a player needs to see the beat.
    fn bar(&self, notes: &[Note], start: u32, lowered: u8) -> Option<Bar> {
        let end = start + self.metre.bar_ticks();
        let mut bar = Bar {
            text: String::new(),
            symbols: 0,
        };
        let mut spelling = Spelling::new(self.key);
        let mut at = start;
        while at < end {
            if at > start && (at - start).is_multiple_of(self.metre.beam_ticks()) {
                bar.text.push(' ');
            }
            let mut chords = self.chords.iter();
            if let Some(chord) = chords.rfind(|chord| chord.start == at) {
                bar.text.push_str(&format!("\"{}\"", chord.name));
            }
            let note = notes.iter().find(|note| note.start <= at && note.end > at);
            let changes = notes.iter().map(|note| note.start);
            let changes = changes.chain(self.chords.iter().map(|chord| chord.start));
            let until = changes
                .chain(note.map(|note| note.end))
                .filter(|tick| *tick > at)
                .fold(end, u32::min);
            let is_silent_bar = note.is_none() && (at, until) == (start, end);
            let length = if is_silent_bar {
                end - start
            } else {
                self.metre.drawable(at - start, until - at)?
            };
            match note {
                Some(note) => {
                    let name = spelling.write(note, lowered, note.start < at);
                    bar.text.push_str(&name);
                }
                None => bar.text.push('z'),
            }
            at += length;
            bar.text.push_str(&eighths(length));
            if note.is_some_and(|note| note.end > at) {
                bar.text.push('-');
            }
            bar.symbols += 1;
        }
        bar.text.push('|');
        Some(bar)
    }
}

impl Metre {
    fn is_compound(self) -> bool {
        self.unit == 8 && self.beats.is_multiple_of(3)
    }

    /// Shorter notes within this length share a beam.
    fn beam_ticks(self) -> u32 {
        let unit = WHOLE / u32::from(self.unit);
        if self.is_compound() {
            3 * unit
        } else {
            unit.max(WHOLE / 4)
        }
    }

    /// The longest single note or rest from a place in the bar. One that starts off the beat ends
    /// at the middle of a bar of four beats, and one that starts between eighths ends at the beat.
    fn drawable(self, at: u32, ticks: u32) -> Option<u32> {
        let beat = self.beam_ticks();
        let group = match (self.beats, self.unit) {
            (4, 4) => 2 * beat,
            _ if self.is_compound() => beat,
            _ => self.bar_ticks(),
        };
        let border = if at.is_multiple_of(beat) {
            self.bar_ticks()
        } else if at.is_multiple_of(WHOLE / 8) {
            group
        } else {
            beat
        };
        let most = ticks.min(border - at % border);
        let plain = (0..7).map(|halvings| WHOLE >> halvings);
        plain
            .flat_map(|length| [length + length / 2, length])
            .find(|length| *length <= most)
    }
}

/// Four bars make a line, as phrases do. Lines with too many notes are halved.
fn lines(bars: &[Bar]) -> Vec<String> {
    bars.chunks(BARS_PER_LINE).flat_map(halved).collect()
}

fn halved(bars: &[Bar]) -> Vec<String> {
    let symbols: usize = bars.iter().map(|bar| bar.symbols).sum();
    if bars.len() > 1 && symbols > SYMBOLS_PER_LINE {
        let (first, second) = bars.split_at(bars.len().div_ceil(2));
        return [halved(first), halved(second)].concat();
    }
    vec![bars.iter().map(|bar| bar.text.as_str()).collect()]
}

/// A length as a multiple of an eighth note.
fn eighths(ticks: u32) -> String {
    let unit = WHOLE / 8;
    let (mut divisor, mut rest) = (unit, ticks % unit);
    while rest > 0 {
        (divisor, rest) = (rest, divisor % rest);
    }
    match (ticks / divisor, unit / divisor) {
        (1, 1) => String::new(),
        (count, 1) => count.to_string(),
        (count, parts) => format!("{count}/{parts}"),
    }
}

/// Names pitches within a bar, with an accidental only where the reader needs one.
struct Spelling {
    key: Key,
    written: Vec<(char, i32, i32)>,
}

impl Spelling {
    fn new(key: Key) -> Self {
        Self {
            key,
            written: Vec::new(),
        }
    }

    /// The rest of a tied note `continues` it and needs no accidental.
    fn write(&mut self, note: &Note, lowered: u8, continues: bool) -> String {
        let letter = note.letter;
        let above_middle = i32::from(note.pitch) - i32::from(lowered) - 60 - semitones(letter);
        let octave = (above_middle + 6).div_euclid(12);
        let accidental = above_middle - 12 * octave;
        let place = (letter, octave);
        let mut known = self.written.iter();
        let known = known.rfind(|(letter, octave, _)| (*letter, *octave) == place);
        let expected = known.map_or(self.key.accidental(letter), |(.., known)| *known);
        let mark = if continues || accidental == expected {
            ""
        } else {
            self.written.push((letter, octave, accidental));
            ["__", "_", "=", "^", "^^"][(accidental + 2) as usize]
        };
        let (letter, marks) = if octave > 0 {
            let marks = "'".repeat(octave as usize - 1);
            (letter.to_ascii_lowercase(), marks)
        } else {
            (letter, ",".repeat(octave.unsigned_abs() as usize))
        };
        format!("{mark}{letter}{marks}")
    }
}
