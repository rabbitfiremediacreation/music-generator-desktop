//! What the runtime reads from an ABC score: its complete bars, and the key, metre and tempo.

use crate::plan::Given;

/// Cut a score after its last complete bar. Returns `None` without a key or a bar with notes.
pub fn complete_bars(score: &str) -> Option<&str> {
    let header = if score.starts_with("K:") {
        0
    } else {
        score.find("\nK:")? + 1
    };
    let body = header + score[header..].find('\n')? + 1;
    let (mut end, mut notes, mut position) = (None, false, body);
    for line in score[body..].split_inclusive('\n') {
        if !is_field(line) {
            for (index, character) in notation(line) {
                match character {
                    '|' if notes => end = Some(position + bar_end(line, index)),
                    'A'..='G' | 'a'..='g' | 'z' | 'Z' => notes = true,
                    _ => {}
                }
            }
        }
        position += line.len();
    }
    end.map(|end| &score[..end])
}

/// Repeats and changes inside a line, which counting bar by bar does not follow.
const UNCOUNTED: [&str; 6] = [":|", "|:", "::", "[V:", "[M:", "[Q:"];

/// The score up to the last group of bars that ends by `seconds`, so that it can be written on
/// from there. A group is a stretch of the first voice with what the other voices play to it.
/// `None` when its length cannot be counted: without tempo or metre, or with one of
/// the `UNCOUNTED` marks.
pub fn until(score: &str, seconds: f64) -> Option<&str> {
    let is_key = |line: &str| line.starts_with("K:");
    let voices = || {
        let body = score.lines().skip_while(|line| !is_key(line)).skip(1);
        body.filter_map(voice)
    };
    let first = voices().next();
    let (mut metre, mut bpm) = (None, None);
    let (mut body, mut leads) = (false, first.is_none());
    let (mut position, mut start, mut time) = (0, 0, 0.0);
    for line in score.split_inclusive('\n') {
        let text = line.trim();
        if let Some(value) = text.strip_prefix("M:").filter(|_| leads || !body) {
            metre = fraction(value);
        } else if let Some(value) = text.strip_prefix("Q:").filter(|_| leads || !body) {
            bpm = tempo(value).filter(|bpm| *bpm > 0.0);
        } else if body && first.is_some() && voice(text).is_some() {
            leads = voice(text) == first;
            start = if leads { position } else { start };
        } else if body && leads && !is_field(text) && !text.starts_with('%') {
            if UNCOUNTED.iter().any(|mark| text.contains(mark)) {
                return None;
            }
            let (beats, unit) = metre?;
            start = if first.is_none() { position } else { start };
            time += bars(text) as f64 * f64::from(beats) * 4.0 / f64::from(unit) * 60.0 / bpm?;
            if time > seconds {
                return Some(without_section(&score[..start]));
            }
        }
        body |= is_key(text);
        position += line.len();
    }
    Some(score)
}

/// The name in a line that changes the voice, such as `V: Vocal`.
fn voice(line: &str) -> Option<&str> {
    line.trim().strip_prefix("V:")?.split_whitespace().next()
}

/// Complete bars of a line. `Z4|` rests for four bars, and a double bar line closes only one.
fn bars(line: &str) -> usize {
    let music: String = notation(line).map(|(_, character)| character).collect();
    let complete = music.split_inclusive('|').filter(|bar| bar.ends_with('|'));
    complete
        .map(|bar| bar.trim_matches(['|', ']', '[', ' ']))
        .filter(|bar| bar.contains(|character: char| character.is_ascii_alphabetic()))
        .map(|bar| {
            let rests = bar.strip_prefix('Z').and_then(|count| count.parse().ok());
            rests.unwrap_or(1)
        })
        .sum()
}

/// Drop a closing `% section` line, so that the next section can be chosen anew.
fn without_section(score: &str) -> &str {
    let last = score.trim_end().rfind('\n').map_or(0, |line| line + 1);
    match score[last..].starts_with('%') {
        true => &score[..last],
        false => score,
    }
}

fn is_field(line: &str) -> bool {
    matches!(line.trim_start().as_bytes(), [name, b':', ..] if name.is_ascii_alphabetic())
}

/// Characters outside comments and quoted chord names, with their position in the line.
fn notation(line: &str) -> impl Iterator<Item = (usize, char)> + '_ {
    let mut quoted = false;
    line.char_indices()
        .take_while(move |(_, character)| *character != '%')
        .filter(move |(_, character)| {
            let outside = !quoted && *character != '"';
            quoted ^= *character == '"';
            outside
        })
}

/// Double bars, closing bars and repeat signs belong to the bar line before them.
fn bar_end(line: &str, bar: usize) -> usize {
    let next = line[bar + 1..].chars().next();
    bar + 1 + usize::from(matches!(next, Some('|' | ']' | ':')))
}

/// Key, metre and tempo, written the way the model writes them into its plan.
pub fn given(score: &str) -> Given {
    let field = |name: &str| {
        score
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .map(str::trim)
    };
    Given {
        keyscale: field("K:").and_then(key),
        timesignature: field("M:")
            .and_then(fraction)
            .map(|(beats, _)| beats.to_string()),
        bpm: field("Q:").and_then(tempo),
        ..Given::default()
    }
}

/// `Bbm` reads as `B♭ minor`. Other modes have no spelling in the plan.
fn key(value: &str) -> Option<String> {
    let mut rest = value.chars();
    let letter = rest.next().filter(|letter| ('A'..='G').contains(letter))?;
    let (accidental, mode) = match rest.as_str() {
        text if text.starts_with('#') => ("#", &text[1..]),
        text if text.starts_with('b') => ("♭", &text[1..]),
        text => ("", text),
    };
    let mode = match mode {
        "" | "maj" | "major" => "major",
        "m" | "min" | "minor" => "minor",
        _ => return None,
    };
    Some(format!("{letter}{accidental} {mode}"))
}

fn fraction(value: &str) -> Option<(u32, u32)> {
    let (upper, lower) = value.trim().split_once('/')?;
    let lower = lower.parse().ok().filter(|lower| *lower > 0)?;
    Some((upper.parse().ok()?, lower))
}

/// Quarter notes per minute, with one decimal place at most.
fn tempo(value: &str) -> Option<f64> {
    let (note, count) = value.split_once('=')?;
    let (upper, lower) = fraction(note)?;
    let bpm = count.trim().parse::<f64>().ok()? * 4.0 * f64::from(upper) / f64::from(lower);
    Some((bpm * 10.0).round() / 10.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unfinished_score_keeps_its_complete_bars() {
        let score = "X:1\nK:Bb\nV: Vocal\n\"Bb|x\"d8c4|B4f";
        assert_eq!(
            complete_bars(score),
            Some("X:1\nK:Bb\nV: Vocal\n\"Bb|x\"d8c4|")
        );
        assert_eq!(complete_bars("K:C\nCDEF|] % end |"), Some("K:C\nCDEF|]"));
        assert_eq!(complete_bars("K:C\nCD|:EF :| G"), Some("K:C\nCD|:EF :|"));
        for incomplete in ["X:1\nK:Bb\nd8", "X:1\nK:C\n|", "CDEF|"] {
            assert_eq!(complete_bars(incomplete), None, "{incomplete}");
        }
    }

    const HEAD: &str = "X:1\nM:2/4\nQ:1/4=60\nV: Vocal clef=treble\nV: Ins\nK:F\n% verse\n";
    const VERSE: &str = "V: Vocal\nz2|\"F|x\"z2|Z2|\nV: Ins\nZ4|\n";
    const OUTRO: &str = "% outro\nV: Vocal\nZ4|\nV: Ins\nZ4|\n";

    #[test]
    fn a_score_is_cut_before_the_group_that_passes_the_time() {
        let score = format!("{HEAD}{VERSE}{OUTRO}");
        let verse = format!("{HEAD}{VERSE}");
        assert_eq!(until(&score, 16.0), Some(score.as_str()));
        assert_eq!(until(&score, 15.9), Some(verse.as_str()));
        assert_eq!(until(&score, 7.9), HEAD.strip_suffix("% verse\n"));
    }

    #[test]
    fn scores_written_by_hand_are_cut_like_the_models_own() {
        let windows = format!("{HEAD}{VERSE}{OUTRO}").replace('\n', "\r\n");
        let verse = format!("{HEAD}{VERSE}").replace('\n', "\r\n");
        assert_eq!(until(&windows, 15.9), Some(verse.as_str()));
        let close = |text: &str| text.replace("V: ", "V:");
        let verse = close(&format!("{HEAD}{VERSE}"));
        assert_eq!(
            until(&close(&format!("{HEAD}{VERSE}{OUTRO}")), 15.9),
            Some(verse.as_str())
        );
        let single = "M:4/4\nQ:1/4=60\nK:C\nCDEF|GABc||\nw: la la\nc4|]\n";
        assert_eq!(until(single, 12.0), Some(single));
        assert_eq!(until(single, 11.0), single.strip_suffix("c4|]\n"));
    }

    #[test]
    fn a_new_metre_counts_from_where_it_stands() {
        let score = "M:4/4\nQ:1/4=60\nK:C\nV:1\nM:1/4\nC|\nV:2\nM:1/4\nC|\nV:1\nM:4/4\nC4|\n";
        assert_eq!(until(score, 5.0), Some(score));
        assert_eq!(until(score, 4.9), score.strip_suffix("V:1\nM:4/4\nC4|\n"));
    }

    #[test]
    fn a_score_of_unknown_length_is_not_cut() {
        for score in [
            "K:C\nCDEF|",
            "M:4/4\nK:C\nCDEF|",
            "M:4/4\nQ:Allegro\nK:C\nCDEF|",
            "M:4/4\nQ:1/4=60\nK:C\n|:CDEF:|",
            "M:4/4\nQ:1/4=60\nK:C\n[V:1]CDEF|",
            "M:4/4\nQ:1/4=60\nK:C\nCDEF|[M:3/4]CDE|",
            "M:4/4\nQ:1/4=60\nK:C\nCDEF|[Q:1/4=90]CDEF|",
        ] {
            assert_eq!(until(score, 60.0), None, "{score}");
        }
    }

    #[test]
    fn reads_the_header_the_way_the_plan_spells_it() {
        let read = given("X:1\nM:6/8\nQ:3/8=100\nK:Bbm\nCDEF|");
        assert_eq!(read.keyscale.as_deref(), Some("B♭ minor"));
        assert_eq!(
            (read.timesignature.as_deref(), read.bpm),
            (Some("6"), Some(150.0))
        );
        let unknown = given("M:C\nQ:Allegro\nK:Ddor\nCDEF|");
        assert!(
            unknown.keyscale.is_none() && unknown.timesignature.is_none() && unknown.bpm.is_none()
        );
    }
}
