//! Cuts a clip into sections of equal length.
use crate::error::{message, Result};
use std::ops::RangeInclusive;

const LENGTHS: RangeInclusive<f64> = 5.0..=300.0;
/// A shorter rest, in seconds, goes to the section before it.
const SHORTEST_REST: f64 = 5.0;

/// The start and end of every section, in seconds.
pub(super) fn sections(start: f64, end: f64, seconds: f64) -> Result<Vec<(f64, f64)>> {
    if !LENGTHS.contains(&seconds) {
        return Err(message("training_section_length"));
    }
    let length = end - start;
    let whole = (length / seconds).floor();
    let rest = length - whole * seconds;
    let count = if rest < SHORTEST_REST {
        whole
    } else {
        whole + 1.0
    };
    let count = count.max(1.0) as usize;
    let border = |index: usize| start + index as f64 * seconds;
    Ok((0..count)
        .map(|index| {
            let last = index + 1 == count;
            (border(index), if last { end } else { border(index + 1) })
        })
        .collect())
}
