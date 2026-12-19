//! Where the sections of a score are in the recording.

use super::{chord, Score, WHOLE};
use serde::Serialize;

/// A section in seconds of the recording. The position is calculated, not measured.
#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct Position {
    pub name: String,
    pub start: f64,
    pub end: f64,
}

impl Score {
    /// Sections within a recording of this length in seconds. The model keeps the tempo of the
    /// score but leaves out the rests before its first note or chord.
    pub fn positions(&self, duration: f64) -> Vec<Position> {
        let seconds =
            |ticks: u32| f64::from(ticks) / f64::from(WHOLE / 4) * 60.0 / self.quarters_per_minute;
        let notes = self.voices.iter().filter_map(|voice| voice.notes.first());
        let mut chords = self.chords.iter();
        let chord = chords.find(|chord| !chord::is_silence(&chord.name));
        let lead = notes
            .map(|note| note.start)
            .chain(chord.map(|chord| chord.start))
            .min();
        let lead = seconds(lead.unwrap_or(0));
        let starts: Vec<f64> = self
            .sections
            .iter()
            .map(|section| seconds(section.first_bar * self.metre.bar_ticks()) - lead)
            .map(|start| start.clamp(0.0, duration))
            .collect();
        let ends = starts.iter().skip(1).copied().chain([duration]);
        self.sections
            .iter()
            .zip(starts.iter().copied().zip(ends))
            .filter(|(_, (start, end))| start < end)
            .map(|(section, (start, end))| Position {
                name: section.name.clone(),
                start,
                end,
            })
            .collect()
    }
}
