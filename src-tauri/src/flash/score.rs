//! The ABC score of a Flash song: voices, chords and sections on one timeline.
//! Reads the notation the model writes. Anything else is a `Problem`, never a guess.

mod arrange;
mod chord;
mod key;
mod lead_sheet;
mod midi;
mod notation;
mod problem;
mod reader;
mod sheet;
#[cfg(test)]
mod tests;
mod timeline;

pub(crate) use arrange::{arrange, Part};
pub(crate) use lead_sheet::LeadSheet;
pub(crate) use problem::Problem;
pub(crate) use sheet::Sheet;
pub(crate) use timeline::Position;

/// Ticks of a whole note. A MIDI quarter note has 480 of them.
const WHOLE: u32 = 1920;

#[derive(Debug)]
pub(crate) struct Score {
    pub quarters_per_minute: f64,
    pub metre: Metre,
    pub key: key::Key,
    pub voices: Vec<Voice>,
    pub chords: Vec<Chord>,
    pub sections: Vec<Section>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Metre {
    pub beats: u8,
    /// Note value of a beat: 4 for a quarter note.
    pub unit: u8,
}

#[derive(Debug, Default)]
pub(crate) struct Voice {
    pub name: String,
    pub notes: Vec<Note>,
    /// Length including rests, in ticks.
    pub end: u32,
}

/// Tied notes are one note.
#[derive(Debug, PartialEq)]
pub(crate) struct Note {
    /// The letter it is written with, which tells D sharp from E flat.
    pub letter: char,
    pub pitch: u8,
    pub start: u32,
    pub end: u32,
}

#[derive(Debug)]
pub(crate) struct Chord {
    pub name: String,
    pub start: u32,
    pub line: usize,
}

/// A named part such as `verse`. It lasts until the next one starts.
#[derive(Debug, PartialEq)]
pub(crate) struct Section {
    pub name: String,
    /// Counted from zero.
    pub first_bar: u32,
    /// The line with its name, counted from zero.
    pub line: usize,
    /// Lines whose last note is tied into this section, counted from zero.
    pub ties: Vec<usize>,
}

impl Metre {
    pub fn bar_ticks(self) -> u32 {
        WHOLE * u32::from(self.beats) / u32::from(self.unit)
    }
}

impl Score {
    pub fn read(text: &str) -> Result<Self, Problem> {
        reader::read(text)
    }

    /// Duration at the tempo of the score.
    pub fn seconds(&self, ticks: u32) -> f64 {
        f64::from(ticks) / f64::from(WHOLE / 4) * 60.0 / self.quarters_per_minute
    }

    /// Length of the longest voice in ticks.
    pub fn end(&self) -> u32 {
        self.voices.iter().map(|voice| voice.end).max().unwrap_or(0)
    }
}
