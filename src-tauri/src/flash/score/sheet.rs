//! What a chord sheet shows of a score.

use super::Score;
use serde::Serialize;

#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct Sheet {
    pub key: String,
    /// Quarter notes per minute.
    pub tempo: f64,
    pub metre: String,
    pub sections: Vec<SheetSection>,
}

/// Music before the first named section has an empty name.
#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct SheetSection {
    pub name: String,
    pub bars: u32,
    pub chords: Vec<SheetChord>,
}

#[derive(Debug, PartialEq, Serialize)]
pub(crate) struct SheetChord {
    pub name: String,
    /// Bars from the start of the section, with the place within the bar as a fraction.
    pub bar: f64,
}

impl Score {
    pub fn sheet(&self) -> Sheet {
        let first = self.sections.first();
        let unnamed = first.map_or(self.end(), |first| first.first_bar * self.metre.bar_ticks());
        let opening = (unnamed > 0).then(|| self.sheet_section("", (0, unnamed)));
        let named = self.sections.iter().enumerate();
        let named =
            named.map(|(index, section)| self.sheet_section(&section.name, self.span(index)));
        Sheet {
            key: self.key.name(),
            tempo: self.quarters_per_minute,
            metre: format!("{}/{}", self.metre.beats, self.metre.unit),
            sections: opening.into_iter().chain(named).collect(),
        }
    }

    fn sheet_section(&self, name: &str, span: (u32, u32)) -> SheetSection {
        let bar_ticks = self.metre.bar_ticks();
        let chords = self.heard_chords(span).into_iter();
        SheetSection {
            name: name.to_owned(),
            bars: (span.1 - span.0).div_ceil(bar_ticks),
            chords: chords
                .filter(|(name, _)| !name.is_empty())
                .map(|(name, start)| SheetChord {
                    name: name.to_owned(),
                    bar: f64::from(start) / f64::from(bar_ticks),
                })
                .collect(),
        }
    }
}
