//! Which part of which song a step learns from. Depends only on the seed and the number of the
//! draw, so a continued training repeats what an unbroken one would have drawn.

/// SplitMix64, a small mixer with well spread results.
fn mix(value: u64) -> u64 {
    let value = value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

/// A number below `limit` for one purpose of one draw.
fn below(limit: usize, seed: u32, purpose: u64, number: u64) -> usize {
    let mixed = mix(mix(mix(seed.into()) ^ purpose) ^ number);
    (mixed % limit as u64) as usize
}

const ORDER: u64 = 1;
const PLACE: u64 = 2;

/// The song of draw `number`. Every song comes once before one repeats.
pub fn song(number: u64, count: usize, seed: u32) -> usize {
    let (round, position) = (number / count as u64, (number % count as u64) as usize);
    let mut order: Vec<usize> = (0..count).collect();
    for index in (1..count).rev() {
        let other = below(index + 1, seed, ORDER, round << 32 | index as u64);
        order.swap(index, other);
    }
    order[position]
}

/// Where the stretch of draw `number` starts in a song of `length` tokens.
pub fn start(number: u64, length: usize, stretch: usize, seed: u32) -> usize {
    below(length.saturating_sub(stretch) + 1, seed, PLACE, number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_song_comes_once_per_round_in_changing_order() {
        let round = |round: u64| -> Vec<usize> {
            (0..12)
                .map(|index| song(12 * round + index, 12, 7))
                .collect()
        };
        let mut sorted = round(0);
        assert_ne!(round(0), round(1));
        sorted.sort_unstable();
        assert_eq!(sorted, (0..12).collect::<Vec<_>>());
    }

    #[test]
    fn a_stretch_lies_inside_of_its_song() {
        assert_eq!(start(5, 400, 750, 1), 0);
        let starts: Vec<usize> = (0..200).map(|number| start(number, 1000, 750, 1)).collect();
        assert!(starts.iter().all(|start| *start <= 250));
        assert!(starts.iter().any(|start| *start < 50) && starts.iter().any(|start| *start > 200));
    }
}
