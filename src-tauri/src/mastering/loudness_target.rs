//! Loudness and peak limit of the targets that a master reaches exactly.
use super::LoudnessTarget;

/// Integrated loudness in LUFS and the true-peak limit in dBTP.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Level {
    pub loudness: f64,
    pub peak: f64,
}

impl LoudnessTarget {
    /// The level to reach, or none for the preset, whose loudness is only an upper bound.
    pub(super) fn level(self) -> Option<Level> {
        let (loudness, peak) = match self {
            Self::Preset => return None,
            Self::Streaming => (-14.0, -1.0),
            Self::Apple => (-16.0, -1.0),
            Self::Loud => (-9.0, -2.0),
        };
        Some(Level { loudness, peak })
    }
}
