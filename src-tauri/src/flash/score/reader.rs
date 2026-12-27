use super::{
    key::Key,
    notation::{symbols, Length, Symbol, Written},
    Chord, Metre, Note, Problem, Score, Section, Voice, WHOLE,
};
use std::collections::HashMap;

/// Longest supported voice. Far above the song length, below the limits of MIDI and of `u32`.
const MAX_TICKS: u32 = 1 << 26;
/// Twice what a request may contain. Imported songs can carry a score of any size.
const MAX_BYTES: usize = 64 * 1024;

struct Header {
    quarters_per_minute: f64,
    metre: Metre,
    /// Unit note length as a fraction of a whole note.
    unit: Length,
    key: Key,
}

/// The parts of a voice that only matter while reading it.
#[derive(Default)]
struct Part {
    voice: Voice,
    bar_start: u32,
    /// Accidentals written earlier in the bar, by letter and octave.
    accidentals: HashMap<(char, i32), i32>,
    /// The note whose tie is still open. It is the last one of the voice.
    tied: Option<Written>,
    /// Where the last note is written, counted from one.
    line: usize,
}

struct Reader {
    header: Header,
    parts: Vec<Part>,
    current: usize,
    chords: Vec<Chord>,
    /// Sections with their starts in ticks.
    sections: Vec<(u32, Section)>,
}

pub(super) fn read(text: &str) -> Result<Score, Problem> {
    if text.len() > MAX_BYTES {
        return Err(Problem::Size);
    }
    let mut lines = text.lines().enumerate();
    let mut fields = HashMap::new();
    let mut voices = Vec::new();
    for (_, line) in lines.by_ref() {
        let Some((name, value)) = field(line) else {
            continue;
        };
        if name == 'V' {
            voices.push(value);
        }
        fields.insert(name, value);
        if name == 'K' {
            break;
        }
    }
    let mut reader = Reader::new(header(&fields)?);
    for voice in voices {
        reader.select(voice);
    }
    reader.current = 0;
    for (index, line) in lines {
        reader.line(index + 1, line.trim())?;
    }
    reader.finish()
}

/// A line such as `K:Bb`, without a comment at its end.
fn field(line: &str) -> Option<(char, &str)> {
    let mut characters = line.chars();
    let name = characters.next().filter(char::is_ascii_alphabetic)?;
    let value = characters.as_str().strip_prefix(':')?;
    Some((name, without_comment(value).trim()))
}

pub(super) fn without_comment(line: &str) -> &str {
    line.split_once('%').map_or(line, |(text, _)| text)
}

/// Whether a line after the header contains music.
pub(super) fn is_music(line: &str) -> bool {
    let line = line.trim();
    field(line).is_none() && !without_comment(line).is_empty()
}

fn fraction(value: &str) -> Option<(u32, u32)> {
    let (upper, lower) = value.trim().split_once('/')?;
    let (upper, lower) = (upper.parse().ok()?, lower.parse().ok()?);
    (upper > 0 && lower > 0).then_some((upper, lower))
}

fn header(fields: &HashMap<char, &str>) -> Result<Header, Problem> {
    fn read<T>(
        fields: &HashMap<char, &str>,
        name: char,
        parse: impl FnOnce(&str) -> Option<T>,
    ) -> Result<T, Problem> {
        fields
            .get(&name)
            .and_then(|value| parse(value))
            .ok_or(Problem::Header(name))
    }
    Ok(Header {
        quarters_per_minute: read(fields, 'Q', tempo)?,
        metre: read(fields, 'M', metre)?,
        unit: read(fields, 'L', |value| {
            let (numerator, denominator) = fraction(value)?;
            Some(Length {
                numerator,
                denominator,
            })
        })?,
        key: read(fields, 'K', Key::parse)?,
    })
}

/// Quarter notes per minute of a value such as `1/4=120`, within the range MIDI can store.
fn tempo(value: &str) -> Option<f64> {
    let (note, count) = value.split_once('=')?;
    let (upper, lower) = fraction(note)?;
    let count: f64 = count.trim().parse().ok()?;
    let tempo = count * 4.0 * f64::from(upper) / f64::from(lower);
    (4.0..=1000.0).contains(&tempo).then_some(tempo)
}

fn metre(value: &str) -> Option<Metre> {
    let (beats, unit) = fraction(value)?;
    let beats = u8::try_from(beats).ok()?;
    let unit = u8::try_from(unit).ok()?;
    (beats <= 32 && unit <= 32 && unit.is_power_of_two()).then_some(Metre { beats, unit })
}

/// Semitones from C up to a letter without accidental.
pub(super) fn semitones(letter: char) -> i32 {
    match letter {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        _ => 11,
    }
}

impl Reader {
    fn new(header: Header) -> Self {
        Self {
            header,
            parts: Vec::new(),
            current: 0,
            chords: Vec::new(),
            sections: Vec::new(),
        }
    }

    /// Continue the voice a `V:` value names.
    fn select(&mut self, value: &str) {
        let name = value.split_whitespace().next().unwrap_or_default();
        let known = self.parts.iter().position(|part| part.voice.name == name);
        self.current = known.unwrap_or_else(|| {
            let mut part = Part::default();
            part.voice.name = name.to_owned();
            self.parts.push(part);
            self.parts.len() - 1
        });
    }

    fn line(&mut self, line: usize, text: &str) -> Result<(), Problem> {
        if let Some(comment) = text.strip_prefix('%') {
            return self.section(line, comment);
        }
        match field(text) {
            Some(('V', value)) => {
                self.select(value);
                Ok(())
            }
            Some(('w' | 'W', _)) => Ok(()),
            Some(_) => Err(notation(line, text)),
            None => self.music(line, without_comment(text)),
        }
    }

    /// Comment lines name the sections. Lines that start with `%%` are typesetting directives.
    fn section(&mut self, line: usize, name: &str) -> Result<(), Problem> {
        let name = name.trim();
        if name.is_empty() || name.starts_with('%') {
            return Ok(());
        }
        let mut sounding = self.parts.iter().filter(|part| part.voice.end > 0);
        let start = sounding.clone().next().map_or(0, |part| part.voice.end);
        if !sounding.all(|part| part.voice.end == start && part.bar_start == start) {
            return Err(Problem::Voices { line });
        }
        let tied = self.parts.iter().filter(|part| part.tied.is_some());
        let section = Section {
            name: name.to_owned(),
            first_bar: start / self.header.metre.bar_ticks(),
            line: line - 1,
            ties: tied.map(|part| part.line - 1).collect(),
        };
        self.sections.retain(|(known, _)| *known != start);
        self.sections.push((start, section));
        Ok(())
    }

    fn music(&mut self, line: usize, text: &str) -> Result<(), Problem> {
        if text.is_empty() {
            return Ok(());
        }
        if self.parts.is_empty() {
            self.select("Melody");
        }
        for symbol in symbols(text).map_err(|unknown| notation(line, unknown))? {
            self.symbol(line, symbol)?;
        }
        Ok(())
    }

    fn symbol(&mut self, line: usize, symbol: Symbol<'_>) -> Result<(), Problem> {
        let bar_ticks = self.header.metre.bar_ticks();
        let part = &mut self.parts[self.current];
        match symbol {
            Symbol::Quoted(name) => {
                if !name.starts_with(['^', '_', '<', '>', '@']) {
                    self.chords.push(Chord {
                        name: name.trim().to_owned(),
                        start: part.voice.end,
                        line,
                    });
                }
            }
            Symbol::Note { note, length, tied } => {
                let pitch = part.pitch(note, self.header.key, line)?;
                let length = self.header.ticks(length, line)?;
                part.sound(note.letter, pitch, length, line)?;
                part.tied = tied.then_some(note);
                part.line = line;
            }
            Symbol::Rest(length) => part.rest(self.header.ticks(length, line)?, line)?,
            Symbol::BarRest(bars) => {
                let ticks = bars
                    .checked_mul(bar_ticks)
                    .filter(|_| part.voice.end == part.bar_start)
                    .ok_or(Problem::Bar { line })?;
                part.rest(ticks, line)?;
                part.bar_start += ticks.saturating_sub(bar_ticks);
            }
            Symbol::Bar => part.close_bar(bar_ticks, line)?,
        }
        Ok(())
    }

    fn finish(self) -> Result<Score, Problem> {
        let voices: Vec<Voice> = self
            .parts
            .into_iter()
            .map(|part| part.voice)
            .filter(|voice| voice.end > 0)
            .collect();
        let end = voices.iter().map(|voice| voice.end).max();
        let end = end.ok_or(Problem::Empty)?;
        let sections = self
            .sections
            .into_iter()
            .filter(|(start, _)| *start < end)
            .map(|(_, section)| section)
            .collect();
        let mut chords = self.chords;
        chords.retain(|chord| chord.start < end);
        chords.sort_by_key(|chord| chord.start);
        chords.dedup_by(|next, chord| next.start == chord.start && next.name == chord.name);
        Ok(Score {
            quarters_per_minute: self.header.quarters_per_minute,
            metre: self.header.metre,
            key: self.header.key,
            voices,
            chords,
            sections,
        })
    }
}

impl Header {
    /// A written length in ticks. Lengths between two ticks are not supported.
    fn ticks(&self, length: Length, line: usize) -> Result<u32, Problem> {
        let whole = u64::from(WHOLE);
        let numerator = u64::from(length.numerator) * u64::from(self.unit.numerator);
        let denominator = u64::from(length.denominator) * u64::from(self.unit.denominator);
        numerator
            .checked_mul(whole)
            .filter(|ticks| ticks % denominator == 0)
            .and_then(|ticks| u32::try_from(ticks / denominator).ok())
            .ok_or_else(|| {
                notation(
                    line,
                    &format!("{}/{}", length.numerator, length.denominator),
                )
            })
    }
}

impl Part {
    /// The sounding pitch: an open tie keeps it, else a written accidental, one from earlier in
    /// the bar, or the key decides.
    fn pitch(&mut self, note: Written, key: Key, line: usize) -> Result<u8, Problem> {
        let place = (note.letter, note.octave);
        if let Some(accidental) = note.accidental {
            self.accidentals.insert(place, accidental);
        } else if self
            .tied
            .is_some_and(|tied| (tied.letter, tied.octave) == place)
        {
            return Ok(self.voice.notes.last().ok_or(Problem::Tie { line })?.pitch);
        }
        let accidental = self.accidentals.get(&place).copied();
        let accidental = accidental.unwrap_or_else(|| key.accidental(note.letter));
        let pitch = 60 + 12 * note.octave + semitones(note.letter) + accidental;
        u8::try_from(pitch)
            .ok()
            .filter(|pitch| *pitch < 128)
            .ok_or_else(|| notation(line, &note.letter.to_string()))
    }

    fn sound(&mut self, letter: char, pitch: u8, length: u32, line: usize) -> Result<(), Problem> {
        let start = self.voice.end;
        let tied = self.tied.take().is_some();
        self.advance(length, line)?;
        let end = self.voice.end;
        match self.voice.notes.last_mut().filter(|_| tied) {
            Some(last) if last.pitch == pitch => last.end = end,
            Some(_) => return Err(Problem::Tie { line }),
            None => self.voice.notes.push(Note {
                letter,
                pitch,
                start,
                end,
            }),
        }
        Ok(())
    }

    fn rest(&mut self, length: u32, line: usize) -> Result<(), Problem> {
        if self.tied.is_some() {
            return Err(Problem::Tie { line });
        }
        self.advance(length, line)
    }

    fn advance(&mut self, length: u32, line: usize) -> Result<(), Problem> {
        let end = self.voice.end.checked_add(length);
        self.voice.end = end
            .filter(|end| *end <= MAX_TICKS)
            .ok_or(Problem::Bar { line })?;
        Ok(())
    }

    /// Bar lines without music since the last one do not count as a bar.
    fn close_bar(&mut self, bar_ticks: u32, line: usize) -> Result<(), Problem> {
        match self.voice.end - self.bar_start {
            0 => {}
            length if length == bar_ticks => self.accidentals.clear(),
            _ => return Err(Problem::Bar { line }),
        }
        self.bar_start = self.voice.end;
        Ok(())
    }
}

fn notation(line: usize, text: &str) -> Problem {
    Problem::Notation {
        line,
        text: text.chars().take(12).collect(),
    }
}
