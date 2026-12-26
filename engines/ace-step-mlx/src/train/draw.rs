//! Which song a step learns from, which section of it and how it is mixed with noise. Depends only
//! on the seed and the number of the draw, so a continued training repeats what an unbroken one
//! would have drawn.

use crate::model::{Decoder, Song, LATENT_WIDTH};
use anyhow::Result;
use mlx_rs::{ops, ops::indexing::IndexOp, random, Array};
use std::f64::consts::TAU;

/// Center and spread of the times before they are pressed between 0 and 1.
const TIME_CENTER: f64 = -0.4;
const TIME_SPREAD: f64 = 1.0;
/// Chance of a draw to hide the texts from the decoder.
const WITHOUT_TEXTS: f64 = 0.15;

/// The longest section of a song that a step learns, in frames of 1/25 second. Memory and time of
/// a step only depend on it, not on the length of the song.
const LONGEST_SECTION: i32 = 800;
/// How far the drawn start of a section may lie outside of a song, as a share of all places it can
/// have. The nearest place then counts, so one section in five is the beginning and one the end.
const OVERHANG: f64 = 1.0 / 3.0;

/// The seed of every measurement, whatever the one of the training is, so that trainings can be
/// compared.
const MEASURING: u32 = 0;
/// How many random times `spread_times` sorts for each one it returns.
const TIMES_PER_SHARE: usize = 101;

/// A recording as the training reads it.
pub struct Recording {
    /// `[1, frames, 64]` in FP32.
    pub latents: Array,
    pub song: Song,
    /// The same without its texts.
    pub untold: Song,
}

impl Recording {
    /// `latents` and `texts` come from the preparation.
    pub fn new(decoder: &Decoder, latents: Array, texts: &Array) -> Result<Self> {
        let given = ops::ones_like(&latents)?;
        let context = ops::concatenate(&[decoder.silence(latents.dim(1)), given], -1)?;
        let song = |texts| Song {
            context: context.clone(),
            texts,
        };
        Ok(Self {
            song: song(decoder.read_texts(texts)?),
            untold: song(decoder.no_texts(texts.dim(1))?),
            latents,
        })
    }
}

/// What the adapter learns from in one go.
pub struct Draw {
    pub song: Song,
    /// `[1, frames, 64]`: the song mixed with noise.
    pub latents: Array,
    /// The share of the noise, `[1]`.
    pub time: Array,
    /// The direction from the song to the noise.
    pub flow: Array,
    /// Random keys, one per pair, for the numbers to leave out.
    pub keys: Option<Array>,
}

impl Draw {
    /// Draw `number` of a training of `pairs` pairs.
    pub fn new(recording: &Recording, number: u64, seed: u32, pairs: usize) -> Result<Self> {
        let song = match chance(seed, HIDDEN, number) < WITHOUT_TEXTS {
            true => &recording.untold,
            false => &recording.song,
        };
        Ok(Self {
            keys: Some(keys(mixed(seed, DROPOUT, number), pairs)),
            ..Self::mix(&recording.latents, song, time(seed, number), number, seed)?
        })
    }

    /// Draw `number` of a measurement at a given time: always with texts, and nothing is left out.
    pub fn measuring(recording: &Recording, number: u64, time: f32) -> Result<Self> {
        Self::mix(&recording.latents, &recording.song, time, number, MEASURING)
    }

    /// Mix a section of a song with noise.
    fn mix(latents: &Array, song: &Song, time: f32, number: u64, seed: u32) -> Result<Self> {
        let time = Array::from_slice(&[time], &[1]);
        let length = latents.dim(1);
        let start = section(length, chance(seed, SECTION, number));
        let cut = |x: &Array| x.index((.., start..length.min(start + LONGEST_SECTION)));
        let latents = cut(latents);
        let shape = [1, latents.dim(1), LATENT_WIDTH];
        let key = random::key(mixed(seed, NOISE, number))?;
        let noise = random::normal::<f32>(&shape, None, None, &key)?;
        Ok(Self {
            song: Song {
                context: cut(&song.context),
                texts: song.texts.clone(),
            },
            latents: &noise * &time + &latents * (Array::from_f32(1.0) - &time),
            flow: noise - latents,
            time,
            keys: None,
        })
    }
}

/// Where the section of a song with `length` frames starts. It is an even frame, because the decoder
/// reads frames in pairs.
fn section(length: i32, chance: f64) -> i32 {
    let last = (length - LONGEST_SECTION).max(0);
    let place = chance * (1.0 + 2.0 * OVERHANG) - OVERHANG;
    (place.clamp(0.0, 1.0) * f64::from(last)) as i32 / 2 * 2
}

/// The larger one of two random times, as the Python trainer draws them. Two even chances give
/// two independent normal values (Box and Muller).
fn time(seed: u32, number: u64) -> f32 {
    let [first, second] = [TIME, OTHER_TIME].map(|purpose| chance(seed, purpose, number));
    let (radius, angle) = ((-2.0 * (1.0 - first).ln()).sqrt(), TAU * second);
    let larger = (radius * angle.cos()).max(radius * angle.sin());
    let value = TIME_CENTER + TIME_SPREAD * larger;
    (1.0 / (1.0 + (-value).exp())) as f32
}

/// `count` times in ascending order that stand for all a training draws, each for an equal share.
pub fn spread_times(count: usize) -> Vec<f32> {
    let drawn = 0..(count * TIMES_PER_SHARE) as u64;
    let mut times: Vec<f32> = drawn.map(|number| time(MEASURING, number)).collect();
    times.sort_by(f32::total_cmp);
    let middles = times.into_iter().skip(TIMES_PER_SHARE / 2);
    middles.step_by(TIMES_PER_SHARE).collect()
}

/// One random key per pair, `[pairs, 2]`.
fn keys(seed: u64, pairs: usize) -> Array {
    let halves = |index| {
        let key = mix(seed ^ index);
        [(key >> 32) as u32, key as u32]
    };
    let keys: Vec<u32> = (0..pairs as u64).flat_map(halves).collect();
    Array::from_slice(&keys, &[pairs as i32, 2])
}

/// SplitMix64, a small mixer with well spread results.
fn mix(value: u64) -> u64 {
    let value = value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

/// Random bits for one purpose of one draw.
fn mixed(seed: u32, purpose: u64, number: u64) -> u64 {
    mix(mix(mix(seed.into()) ^ purpose) ^ number)
}

/// An even chance from 0 up to but not including 1.
fn chance(seed: u32, purpose: u64, number: u64) -> f64 {
    (mixed(seed, purpose, number) >> 11) as f64 / (1u64 << 53) as f64
}

const ORDER: u64 = 1;
const TIME: u64 = 2;
const OTHER_TIME: u64 = 3;
const HIDDEN: u64 = 4;
const NOISE: u64 = 5;
const DROPOUT: u64 = 6;
const SECTION: u64 = 7;

/// The song of draw `number`. Every song comes once before one repeats.
pub fn song(number: u64, count: usize, seed: u32) -> usize {
    let (round, position) = (number / count as u64, (number % count as u64) as usize);
    let mut order: Vec<usize> = (0..count).collect();
    for index in (1..count).rev() {
        let other = mixed(seed, ORDER, round << 32 | index as u64) % (index as u64 + 1);
        order.swap(index, other as usize);
    }
    order[position]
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
    fn short_songs_are_learned_whole_and_long_ones_in_sections() {
        for length in [25, LONGEST_SECTION] {
            assert_eq!(section(length, chance(7, SECTION, 1)), 0);
        }
        let starts = (0..10_000).map(|number| section(6000, chance(7, SECTION, number)));
        let starts: Vec<i32> = starts.collect();
        let share = |place| {
            let hits = starts.iter().filter(|start| **start == place).count();
            hits as f64 / starts.len() as f64
        };
        assert!((share(0) - 0.2).abs() < 0.02 && (share(5200) - 0.2).abs() < 0.02);
        assert!(starts
            .iter()
            .all(|start| (0..=5200).contains(start) && start % 2 == 0));
    }

    /// The mean of the larger of two normal values is one over the square root of pi.
    #[test]
    fn times_lean_towards_the_noise_like_those_of_the_python_trainer() {
        let mean_logit = |times: Vec<f32>| {
            let logits = times
                .iter()
                .map(|t| f64::from(*t))
                .map(|t| (t / (1.0 - t)).ln());
            logits.sum::<f64>() / times.len() as f64
        };
        let mean = mean_logit((0..20_000).map(|number| time(7, number)).collect());
        assert!((mean - (TIME_CENTER + 0.5642)).abs() < 0.02, "{mean}");
        let few = mean_logit(spread_times(12));
        assert!((few - mean).abs() < 0.05, "{few}");
    }
}
