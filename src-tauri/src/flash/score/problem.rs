use crate::error::{message, Error};
use std::fmt;

/// Why a score cannot be read. The interface turns the text form, `kind:line:detail`, into a sentence.
#[derive(Debug, PartialEq)]
pub(crate) enum Problem {
    /// A header field such as `Q:` is missing or has an unknown value.
    Header(char),
    Notation {
        line: usize,
        text: String,
    },
    /// A bar does not have the length its metre asks for.
    Bar {
        line: usize,
    },
    /// A tie leads to another pitch or to a rest.
    Tie {
        line: usize,
    },
    /// The voices do not reach the start of a section together.
    Voices {
        line: usize,
    },
    Chord {
        line: usize,
        name: String,
    },
    Empty,
    Size,
    /// The sections cannot take this order without changing their music.
    Arrangement,
}

impl fmt::Display for Problem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Header(field) => write!(formatter, "flash_score_header::{field}:"),
            Self::Notation { line, text } => {
                write!(formatter, "flash_score_notation:{line}:{text}")
            }
            Self::Bar { line } => write!(formatter, "flash_score_bar:{line}:"),
            Self::Tie { line } => write!(formatter, "flash_score_tie:{line}:"),
            Self::Voices { line } => write!(formatter, "flash_score_voices:{line}:"),
            Self::Chord { line, name } => write!(formatter, "flash_score_chord:{line}:{name}"),
            Self::Empty => write!(formatter, "flash_score_empty::"),
            Self::Arrangement => write!(formatter, "flash_score_arrangement::"),
            Self::Size => write!(formatter, "flash_score_size::"),
        }
    }
}

impl From<Problem> for Error {
    fn from(problem: Problem) -> Self {
        message(problem.to_string())
    }
}
