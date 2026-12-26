const BY_FIFTHS: [char; 7] = ['F', 'C', 'G', 'D', 'A', 'E', 'B'];

/// A major or minor key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Key {
    /// Sharps of the key signature; flats are negative.
    pub fifths: i8,
    pub minor: bool,
}

impl Key {
    /// Read a `K:` value such as `Bb` or `C#m`.
    pub fn parse(value: &str) -> Option<Self> {
        let letter = value.chars().next()?;
        let position = BY_FIFTHS.iter().position(|known| *known == letter)? as i8;
        let rest = &value[1..];
        let (accidental, mode) = if let Some(mode) = rest.strip_prefix('#') {
            (1, mode)
        } else if let Some(mode) = rest.strip_prefix('b') {
            (-1, mode)
        } else {
            (0, rest)
        };
        let minor = match mode.trim() {
            "" | "maj" | "major" => false,
            "m" | "min" | "minor" => true,
            _ => return None,
        };
        let fifths = position - 1 + 7 * accidental - if minor { 3 } else { 0 };
        (-7..=7).contains(&fifths).then_some(Self { fifths, minor })
    }

    /// The name in the form `parse` reads.
    pub fn name(self) -> String {
        let place = self.fifths + 1 + if self.minor { 3 } else { 0 };
        let letter = BY_FIFTHS[place.rem_euclid(7) as usize];
        let accidental = ["b", "", "#"][(place.div_euclid(7) + 1) as usize];
        let mode = if self.minor { "m" } else { "" };
        format!("{letter}{accidental}{mode}")
    }

    /// Semitones the signature adds to a letter from `A` to `G`.
    pub fn accidental(self, letter: char) -> i32 {
        let count = usize::from(self.fifths.unsigned_abs());
        let position = BY_FIFTHS.iter().position(|known| *known == letter);
        match position {
            Some(position) if self.fifths > 0 && position < count => 1,
            Some(position) if self.fifths < 0 && position >= 7 - count => -1,
            _ => 0,
        }
    }
}
