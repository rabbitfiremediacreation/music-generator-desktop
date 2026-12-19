//! The symbols of one line of music.

/// A multiple of the unit note length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Length {
    pub numerator: u32,
    pub denominator: u32,
}

/// A note as written. Its sounding pitch also depends on the key and the bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Written {
    pub letter: char,
    /// Zero for the octave from middle C.
    pub octave: i32,
    pub accidental: Option<i32>,
}

#[derive(Debug, PartialEq)]
pub(super) enum Symbol<'a> {
    Note {
        note: Written,
        length: Length,
        tied: bool,
    },
    Rest(Length),
    /// Rests for whole bars.
    BarRest(u32),
    Bar,
    /// A chord name or annotation between quotation marks.
    Quoted(&'a str),
}

/// Split a line into symbols. The error is the text that starts with the unknown one.
pub(super) fn symbols(line: &str) -> Result<Vec<Symbol<'_>>, &str> {
    let mut rest = line.trim();
    let mut found = Vec::new();
    while !rest.is_empty() {
        let (symbol, after) = symbol(rest).ok_or(rest)?;
        found.push(symbol);
        rest = after.trim_start();
    }
    Ok(found)
}

fn symbol(text: &str) -> Option<(Symbol<'_>, &str)> {
    let first = text.chars().next()?;
    let after = &text[first.len_utf8()..];
    match first {
        '"' => after
            .split_once('"')
            .map(|(name, rest)| (Symbol::Quoted(name), rest)),
        '|' => {
            let rest = after.strip_prefix(['|', ']']).unwrap_or(after);
            (!rest.starts_with(':')).then_some((Symbol::Bar, rest))
        }
        'z' => length(after).map(|(length, rest)| (Symbol::Rest(length), rest)),
        'Z' => number(after).map(|(count, rest)| (Symbol::BarRest(count.unwrap_or(1)), rest)),
        _ => note(text),
    }
}

fn note(text: &str) -> Option<(Symbol<'_>, &str)> {
    let (accidental, text) = accidental(text);
    let first = text.chars().next()?;
    let letter = first.to_ascii_uppercase();
    if !('A'..='G').contains(&letter) {
        return None;
    }
    let after = &text[1..];
    let rest = after.trim_start_matches(['\'', ',']);
    let marks = &after[..after.len() - rest.len()];
    let up = marks.matches('\'').count() as i32;
    let octave = i32::from(first.is_ascii_lowercase()) + 2 * up - marks.len() as i32;
    let (length, rest) = length(rest)?;
    let after_tie = rest.strip_prefix('-');
    let note = Written {
        letter,
        octave,
        accidental,
    };
    Some((
        Symbol::Note {
            note,
            length,
            tied: after_tie.is_some(),
        },
        after_tie.unwrap_or(rest),
    ))
}

fn accidental(text: &str) -> (Option<i32>, &str) {
    [("^^", 2), ("^", 1), ("__", -2), ("_", -1), ("=", 0)]
        .into_iter()
        .find_map(|(mark, semitones)| Some((Some(semitones), text.strip_prefix(mark)?)))
        .unwrap_or((None, text))
}

/// `3`, `3/2`, `/2`, or `/` for a half and `//` for a quarter. Nothing means one unit.
fn length(text: &str) -> Option<(Length, &str)> {
    let (numerator, rest) = number(text)?;
    let after = rest.trim_start_matches('/');
    let (denominator, rest) = match rest.len() - after.len() {
        0 => (1, rest),
        1 => {
            let (denominator, rest) = number(after)?;
            (denominator.unwrap_or(2), rest)
        }
        2 => (4, after),
        _ => return None,
    };
    let numerator = numerator.unwrap_or(1);
    (numerator > 0 && denominator > 0).then_some((
        Length {
            numerator,
            denominator,
        },
        rest,
    ))
}

/// Digits at the start of the text. `None` means that the number is too large.
fn number(text: &str) -> Option<(Option<u32>, &str)> {
    let rest = text.trim_start_matches(|character: char| character.is_ascii_digit());
    let digits = &text[..text.len() - rest.len()];
    if digits.is_empty() {
        return Some((None, rest));
    }
    Some((Some(digits.parse().ok()?), rest))
}
