//! The sections of a score in another order, each with its own music.

use super::{chord, reader, Note, Problem, Score, Voice};
use crate::flash::options::MAX_SCORE_BYTES;
use serde::Serialize;

/// A section as the score writes it, with its length at the tempo of the score.
#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct Part {
    pub name: String,
    pub seconds: f64,
}

impl Score {
    pub fn parts(&self) -> Vec<Part> {
        (0..self.sections.len())
            .map(|index| {
                let (start, end) = self.span(index);
                Part {
                    name: self.sections[index].name.clone(),
                    seconds: self.seconds(end - start),
                }
            })
            .collect()
    }

    /// First and last tick of a section.
    pub(super) fn span(&self, index: usize) -> (u32, u32) {
        let start = |index: usize| {
            let section = self.sections.get(index);
            section.map(|section| section.first_bar * self.metre.bar_ticks())
        };
        (
            start(index).unwrap_or(self.end()),
            start(index + 1).unwrap_or(self.end()),
        )
    }

    /// The chord a section needs at a new place because it has none of its own at its start.
    /// Before the first chord of the score this is silence, or a new neighbour's chord would go on.
    fn missing_chord(&self, index: usize) -> Option<&str> {
        let (start, _) = self.span(index);
        match self.chords.iter().rfind(|chord| chord.start <= start) {
            Some(chord) => (chord.start < start).then_some(&chord.name),
            None => (!self.chords.is_empty()).then_some(chord::SILENCE),
        }
    }

    /// The chords that sound between two ticks, in ticks from the first one.
    pub(super) fn heard_chords(&self, (start, end): (u32, u32)) -> Vec<(&str, u32)> {
        let opening = self.chords.iter().rfind(|chord| chord.start <= start);
        let opening = opening.filter(|chord| !chord::is_silence(&chord.name));
        let inside = self.chords.iter();
        let inside = inside.filter(|chord| chord.start > start && chord.start < end);
        opening
            .into_iter()
            .chain(inside)
            .map(|chord| (chord.name.as_str(), chord.start.saturating_sub(start)))
            .collect()
    }

    /// What each voice plays within a section, in ticks from its start.
    fn heard(&self, index: usize) -> Vec<(&str, Vec<Note>)> {
        let (start, end) = self.span(index);
        let inside = |voice: &Voice| {
            let notes = voice.notes.iter();
            notes
                .filter(|note| note.start < end && note.end > start)
                .map(|note| Note {
                    letter: note.letter,
                    pitch: note.pitch,
                    start: note.start.max(start) - start,
                    end: note.end.min(end) - start,
                })
                .collect()
        };
        let voices = self.voices.iter();
        let mut heard: Vec<_> = voices
            .map(|voice| (voice.name.as_str(), inside(voice)))
            .collect();
        heard.sort_unstable_by_key(|(name, _)| *name);
        heard
    }

    fn has_equal_voices(&self) -> bool {
        self.voices.iter().all(|voice| voice.end == self.end())
    }
}

/// Write the sections of a score in this order. An index may repeat or be left out.
/// Ties and chords that reached into a section from another neighbour end at the new border.
/// The result is read again, and anything but the same music per section is refused.
pub(crate) fn arrange(text: &str, order: &[usize]) -> Result<String, Problem> {
    let source = Score::read(text)?;
    let lines: Vec<&str> = text.trim_end().lines().collect();
    if !source.has_equal_voices() {
        return Err(Problem::Voices { line: lines.len() });
    }
    if order.is_empty() || order.iter().any(|index| *index >= source.sections.len()) {
        return Err(Problem::Arrangement);
    }
    let mut arranged = lines[..source.sections[0].line].join("\n");
    for (position, &index) in order.iter().enumerate() {
        let follows = match position {
            0 => index == 0,
            _ => order[position - 1] + 1 == index,
        };
        let continues = order.get(position + 1) == Some(&(index + 1));
        for line in section_lines(&source, &lines, index, follows, continues) {
            arranged.push('\n');
            arranged.push_str(&line);
        }
        if arranged.len() > MAX_SCORE_BYTES {
            return Err(Problem::Size);
        }
    }
    let result = Score::read(&arranged).map_err(|_| Problem::Arrangement)?;
    let same_music = result.sections.len() == order.len()
        && result.has_equal_voices()
        && order.iter().enumerate().all(|(position, &index)| {
            result.sections[position].name == source.sections[index].name
                && result.heard(position) == source.heard(index)
                && result.heard_chords(result.span(position))
                    == source.heard_chords(source.span(index))
        });
    same_music.then_some(arranged).ok_or(Problem::Arrangement)
}

/// The lines of a section. It opens with its chord unless it `follows` its old neighbour, and
/// its last notes keep their ties only if the old neighbour `continues` them.
fn section_lines(
    score: &Score,
    lines: &[&str],
    index: usize,
    follows: bool,
    continues: bool,
) -> Vec<String> {
    let next = score.sections.get(index + 1);
    let first = score.sections[index].line;
    let last = next.map_or(lines.len(), |next| next.line);
    let mut written: Vec<String> = lines[first..last]
        .iter()
        .map(|line| line.to_string())
        .collect();
    for tied in next
        .filter(|_| !continues)
        .iter()
        .flat_map(|next| &next.ties)
    {
        if let Some(line) = tied.checked_sub(first).and_then(|at| written.get_mut(at)) {
            remove_last_tie(line);
        }
    }
    let chord = score.missing_chord(index).filter(|_| !follows);
    let opening = written.iter_mut().find(|line| reader::is_music(line));
    if let (Some(chord), Some(line)) = (chord, opening) {
        line.insert_str(0, &format!("\"{chord}\""));
    }
    written
}

/// Hyphens within a chord name or annotation are not ties.
fn remove_last_tie(line: &mut String) {
    let mut quoted = false;
    let mut music = reader::without_comment(line).char_indices();
    let tie = music.rfind(|(_, character)| {
        quoted ^= *character == '"';
        *character == '-' && !quoted
    });
    if let Some((tie, _)) = tie {
        line.remove(tie);
    }
}
