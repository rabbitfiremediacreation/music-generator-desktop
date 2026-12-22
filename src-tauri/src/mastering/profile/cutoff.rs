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
/// Codecs and former sample rates cut off above this many hertz. Below, a steep fall is music, like
/// the end of a bass.
const LOWEST: f64 = 10_000.0;
/// The least fall over an edge in decibels. Music would have to lose over 60 dB per octave.
const DROP: f64 = 12.0;

/// The frequency in hertz where the song is cut off below `to`, if it is. `density` gives the level
/// of a range in decibels per octave, or nothing for silence.
pub(super) fn cutoff(to: f64, density: impl Fn((f64, f64)) -> Option<f64>) -> Option<f64> {
    // The octave below only serves as the surroundings of the first edge.
    let frequency = |slice: usize| LOWEST * 2f64.powf(slice as f64 / SLICES as f64 - 1.0);
    let slices: Vec<f64> = (0..)
        .map(|slice| (frequency(slice), frequency(slice + 1)))
        .take_while(|(_, high)| *high <= to)
        .map(|slice| density(slice).unwrap_or(-200.0))
        .collect();
    // Means of decibels, so that a single whistling tone does not count as music.
    let mean = |start: usize| slices[start..start + SIDE].iter().sum::<f64>() / SIDE as f64;
    let mut beyond = f64::NEG_INFINITY;
    let mut first = None;
    for edge in (SLICES..(slices.len() + 1).checked_sub(SIDE + EDGE)?).rev() {
        beyond = beyond.max(mean(edge + EDGE));
        // A loud tone or instrument ends steeply too, but stands out from the octave around it. A
        // dark song falls below the octave, but not below its side. An edge falls below both.
        let octave = quantile(&mut slices[edge - SLICES..edge].to_vec(), 0.5)?;
        let quiet = octave.min(mean(edge - SIDE)) - DROP;
        if beyond < quiet {
            first = Some((edge, quiet));
        }
    }
    let (edge, quiet) = first?;
    (edge..slices.len())
        .find(|&slice| slices[slice] < quiet)
        .map(frequency)
}
