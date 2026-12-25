//! Turns down peaks near full scale, as the encoder was trained to hear loud masters.

use std::collections::VecDeque;
use training_kit::wav::Stereo;

const CEILING: f32 = 0.98;
/// Samples on each side over which the gain falls and rises again.
const REACH: usize = 480;

/// For every position the smallest gain within reach.
fn smallest_nearby(gains: &[f32]) -> Vec<f32> {
    let mut candidates: VecDeque<usize> = VecDeque::new();
    let mut entering = gains.iter().enumerate();
    let window = |position: usize| {
        for (index, gain) in entering.by_ref().take(match position {
            0 => REACH + 1,
            _ => 1,
        }) {
            while candidates.back().is_some_and(|last| gains[*last] >= *gain) {
                candidates.pop_back();
            }
            candidates.push_back(index);
        }
        while candidates
            .front()
            .is_some_and(|first| first + REACH < position)
        {
            candidates.pop_front();
        }
        gains[candidates[0]]
    };
    (0..gains.len()).map(window).collect()
}

/// For every position the mean within reach.
fn mean_nearby(gains: &[f32]) -> Vec<f32> {
    let mut sums = vec![0.0_f64];
    for gain in gains {
        sums.push(sums[sums.len() - 1] + f64::from(*gain));
    }
    (0..gains.len())
        .map(|position| {
            let (start, end) = (
                position.saturating_sub(REACH),
                (position + REACH + 1).min(gains.len()),
            );
            ((sums[end] - sums[start]) / (end - start) as f64) as f32
        })
        .collect()
}

/// Leave a recording without such peaks as it is.
pub fn limit(mut recording: Stereo) -> Stereo {
    let [left, right] = &recording.0;
    let levels = left.iter().zip(right);
    let levels: Vec<f32> = levels.map(|(l, r)| l.abs().max(r.abs())).collect();
    if levels.iter().all(|level| *level <= CEILING) {
        return recording;
    }
    let gains: Vec<f32> = levels
        .iter()
        .map(|level| (CEILING / level.max(1e-9)).min(1.0))
        .collect();
    let gains = mean_nearby(&smallest_nearby(&gains));
    for channel in &mut recording.0 {
        for (sample, gain) in channel.iter_mut().zip(&gains) {
            *sample *= gain;
        }
    }
    recording
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_surroundings_of_a_peak_get_quieter() {
        let mut left = vec![0.5; 4000];
        left[2000] = 1.96;
        let Stereo([left, right]) = limit(Stereo([left, vec![0.5; 4000]]));
        assert!((left[2000] - 0.98).abs() < 1e-4);
        assert_eq!((left[1000], right[3000]), (0.5, 0.5));
        assert!(right[2000] < 0.26 && right[1500] < 0.5 && right[1500] > 0.25);
    }
}
