//! Where a codec, a filter or a former sample rate cut a song off. Such an edge is far steeper than
//! any fall of music, and nothing comes back above it. What remains there, like the noise of 16
//! bits, may be louder or quieter: only the edge itself tells it from real highs.

/// Slices per octave, fine enough to tell cutoffs of common bitrates apart.
const SLICES: f64 = 96.0;
/// An eighth of an octave on each side of the edge is compared, in slices.
const SIDE: usize = 12;
/// How wide the edge itself may be, in slices.
const EDGE: usize = 6;
/// The least fall over an edge in decibels. Music would have to lose over 60 dB per octave.
const DROP: f64 = 12.0;

/// The frequency between `from` and `to` in hertz where the song ends, if it is cut off. `density`
/// gives the level of a range in decibels per octave, or nothing for silence.
pub(super) fn cutoff(
    from: f64,
    to: f64,
    density: impl Fn((f64, f64)) -> Option<f64>,
) -> Option<f64> {
    let edge = |slice: usize| from * 2f64.powf(slice as f64 / SLICES);
    let slices: Vec<f64> = (0..)
        .map(|slice| (edge(slice), edge(slice + 1)))
        .take_while(|(_, high)| *high <= to)
        .map(|slice| density(slice).unwrap_or(-200.0))
        .collect();
    let (start, level) = steepest(&slices)?;
    let last = (start..=start + SIDE + EDGE)
        .rev()
        .find(|&slice| slices[slice] >= level - DROP)?;
    Some(edge(last + 1))
}

/// The side below the steepest edge, as its first slice and its mean level.
fn steepest(slices: &[f64]) -> Option<(usize, f64)> {
    // Means of decibels, so that a single whistling tone does not count as music.
    let sides: Vec<f64> = slices
        .windows(SIDE)
        .map(|side| side.iter().sum::<f64>() / SIDE as f64)
        .collect();
    let mut above = f64::NEG_INFINITY;
    let mut steepest = None;
    let mut most = DROP;
    for start in (0..sides.len().checked_sub(SIDE + EDGE)?).rev() {
        above = above.max(sides[start + SIDE + EDGE]);
        let drop = sides[start] - above;
        if drop > most {
            most = drop;
            steepest = Some((start, sides[start]));
        }
    }
    steepest
}
