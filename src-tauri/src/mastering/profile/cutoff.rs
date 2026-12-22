//! Where a codec, a filter or a former sample rate cut a song off. Such an edge is far steeper than
//! any fall of music, and nothing comes back above it. What remains there, like the noise of 16
//! bits, may be louder or quieter: only the edge itself tells it from real highs.
use super::quantile;

/// Slices per octave, fine enough to tell cutoffs of common bitrates apart.
const SLICES: usize = 96;
/// Levels right below and above an edge are means over an eighth of an octave, in slices.
const SIDE: usize = 12;
/// How wide the first fall of an edge may be, in slices.
const EDGE: usize = 6;
/// The least fall over an edge in decibels. Music would have to lose over 60 dB per octave.
const DROP: f64 = 12.0;

/// The frequency in hertz where the song ends, if it is cut off above `from` and below `to`.
/// `density` gives the level of a range in decibels per octave, or nothing for silence.
pub(super) fn cutoff(
    from: f64,
    to: f64,
    density: impl Fn((f64, f64)) -> Option<f64>,
) -> Option<f64> {
    // The octave below `from` only serves as the surroundings of the first edge.
    let frequency = |slice: usize| from * 2f64.powf(slice as f64 / SLICES as f64 - 1.0);
    let slices: Vec<f64> = (0..)
        .map(|slice| (frequency(slice), frequency(slice + 1)))
        .take_while(|(_, high)| *high <= to)
        .map(|slice| density(slice).unwrap_or(-200.0))
        .collect();
    let (edge, level) = first_edge(&slices)?;
    let beyond = (edge + 2 * SIDE + EDGE).min(slices.len());
    let last = (0..beyond)
        .rev()
        .find(|&slice| slices[slice] >= level - DROP)?;
    Some(frequency(last + 1))
}

/// Where the lasting fall begins: the first slice above the music and the level of the music.
fn first_edge(slices: &[f64]) -> Option<(usize, f64)> {
    // Means of decibels, so that a single whistling tone does not count as music.
    let sides: Vec<f64> = slices
        .windows(SIDE)
        .map(|side| side.iter().sum::<f64>() / SIDE as f64)
        .collect();
    let mut above = f64::NEG_INFINITY;
    let mut first = None;
    for edge in (SLICES..(slices.len() + 1).checked_sub(SIDE + EDGE)?).rev() {
        above = above.max(sides[edge + EDGE]);
        let level = surroundings(&slices[edge - SLICES..edge]).min(sides[edge - SIDE]);
        if level - above > DROP {
            first = Some((edge, level));
        }
    }
    first
}

/// The usual level of an octave. A loud tone or instrument ends steeply too, but it stands out from
/// its surroundings, while music that is cut off fills them. The side alone would take it for an
/// edge, the octave alone the fall of a dark song: an edge falls below both.
fn surroundings(octave: &[f64]) -> f64 {
    quantile(&mut octave.to_vec(), 0.5).unwrap_or(f64::NEG_INFINITY)
}
