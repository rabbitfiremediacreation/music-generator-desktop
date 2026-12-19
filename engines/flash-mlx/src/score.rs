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

/// The score up to the last group of voices that ends by `seconds`. A score groups a few bars
/// of every voice, the first voice leading; a score without tempo or metre is kept whole.
pub fn until(score: &str, seconds: f64) -> &str {
    let Some(bar) = bar_seconds(score) else {
        return score;
    };
    let mut groups = score.match_indices("\nV: Vocal\n").map(|(at, _)| at + 1);
    let Some(mut start) = groups.next() else {
        return score;
    };
    let mut bars = 0;
    for end in groups.chain([score.len()]) {
        bars += leading_bars(&score[start..end]);
        if bars as f64 * bar > seconds {
            return without_section(&score[..start]);
        }
        start = end;
    }
    score
}

fn bar_seconds(score: &str) -> Option<f64> {
    let field = |name: &str| score.lines().find_map(|line| line.strip_prefix(name));
    let (beats, unit) = field("M:").and_then(fraction)?;
    let bpm = field("Q:").and_then(tempo).filter(|bpm| *bpm > 0.0)?;
    Some(f64::from(beats) * 4.0 / f64::from(unit) * 60.0 / bpm)
}

/// Bars of a group's first voice. `Z4|` rests for four bars.
fn leading_bars(group: &str) -> usize {
    let voice = group
        .lines()
        .skip(1)
        .take_while(|line| !line.starts_with("V:"));
    voice
        .map(|line| {
            let bars: String = notation(line).map(|(_, character)| character).collect();
            let bars = bars.split_inclusive('|').filter(|bar| bar.ends_with('|'));
            bars.map(rested_bars).sum::<usize>()
        })
        .sum()
}

fn rested_bars(bar: &str) -> usize {
    let count = bar
        .strip_prefix('Z')
        .and_then(|rest| rest.strip_suffix('|'));
    count.and_then(|count| count.parse().ok()).unwrap_or(1)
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

    #[test]
    fn a_score_is_cut_before_the_group_that_passes_the_time() {
        let head = "X:1\nM:2/4\nQ:1/4=60\nV: Vocal clef=treble\nK:F\n% verse\n";
        let verse = "V: Vocal\nz2|\"F|x\"z2|Z2|\nV: Ins\nZ4|\n";
        let outro = "% outro\nV: Vocal\nZ4|\nV: Ins\nZ4|\n";
        let score = format!("{head}{verse}{outro}");
        assert_eq!(until(&score, 16.0), score);
        assert_eq!(until(&score, 15.9), format!("{head}{verse}"));
        assert_eq!(until(&score, 7.9), head.replace("% verse\n", ""));
        assert_eq!(until("K:C\nCDEF|", 1.0), "K:C\nCDEF|");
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
