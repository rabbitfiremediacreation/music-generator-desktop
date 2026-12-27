//! How a finished song ends: when it was last heard, whether it breaks off, and its fade-out.
use super::{
    audio::{Block, Source},
    chain::Stage,
    excerpt,
    work::Work,
};
use crate::error::Result;
use std::{f64::consts::FRAC_PI_2, ops::Range, path::Path};

#[cfg(test)]
mod tests;

/// The longest fade-out in seconds. A passage of the ending still has room for what comes before.
pub(crate) const LONGEST: f64 = 15.0;
/// Quieter windows at the end of a file count as silence, in decibels below full scale.
const SILENCE_DB: f64 = -60.0;
/// How many windows of the song are measured in a second.
const WINDOWS: usize = 100;
/// The windows that tell how loud a moment sounds, 400 ms.
const MOMENT: usize = 40;
/// The windows before the end that a song is compared with, 30 s.
const RECENT: usize = 30 * WINDOWS;
/// The last windows of the file, 100 ms. A song that breaks off is still loud in them.
const LAST: usize = 10;
/// A song breaks off if its last windows are at most this far below its loud moments.
const BREAKS_OFF_DB: f64 = -20.0;
/// Moments down to this far below the loud ones still sound full.
const FULL_DB: f64 = -6.0;
/// A song that sounded full this shortly before its end does not decay by itself, in seconds.
const SUDDEN: f64 = 0.5;
/// The proposal for a song that breaks off at its full level, in seconds.
const USUAL: f64 = 6.0;
/// A proposal takes at most this share of the song.
const SHARE: f64 = 0.25;
/// Proposals are whole multiples of this, in seconds.
const STEP: f64 = 0.5;
/// Seconds of silence after the ending in its passage.
const PAUSE: u64 = 1;

/// The end of one song, always measured from the original.
pub(super) struct Ending {
    /// The mean power of each window.
    powers: Vec<f64>,
    rate: u32,
    /// The first frame after the last audible window, zero for silence.
    end: u64,
}

impl Ending {
    pub fn of(source: &Path, work: &Work) -> Result<Self> {
        let mut source = Source::open(source)?;
        let window = source.rate as usize / WINDOWS;
        let (mut block, mut rest, mut powers) = (Block::new(), Block::new(), Vec::new());
        loop {
            work.check()?;
            source.read(&mut block)?;
            if block.is_empty() {
                break;
            }
            rest.append(&mut block);
            let whole = rest.len() - rest.len() % window;
            powers.extend(rest[..whole].chunks(window).map(power));
            rest.drain(..whole);
        }
        if !rest.is_empty() {
            powers.push(power(&rest));
        }
        let heard = powers
            .iter()
            .rposition(|&power| power > ratio(SILENCE_DB))
            .map_or(0, |last| last + 1);
        Ok(Self {
            end: ((heard * window) as u64).min(source.frames),
            rate: source.rate,
            powers,
        })
    }

    /// When the song was last heard, in seconds.
    pub fn seconds(&self) -> f64 {
        self.end as f64 / f64::from(self.rate)
    }

    /// The whole seconds that let the ending be heard, with a pause after it.
    pub fn passage(&self) -> Range<u64> {
        let end = self.seconds().ceil() as u64 + PAUSE;
        end.saturating_sub(excerpt::SECONDS)..end
    }

    /// The fade-out in seconds that suits a song that breaks off, or `None` if it ends in silence
    /// or decays by itself. It begins where a decay that is cut off sets in.
    pub fn proposal(&self) -> Option<f64> {
        let recent = &self.powers[self.powers.len().saturating_sub(RECENT)..];
        let moments: Vec<f64> = recent.windows(MOMENT).map(mean).collect();
        let loud = loud(&moments)?;
        let last = mean(&recent[recent.len() - LAST..]);
        if self.end == 0 || last < loud * ratio(BREAKS_OFF_DB) {
            return None;
        }
        let full = moments
            .iter()
            .rposition(|&power| power >= loud * ratio(FULL_DB))?;
        let decay = (moments.len() - 1 - full) as f64 / WINDOWS as f64;
        let wanted = if decay < SUDDEN {
            USUAL
        } else {
            (decay / STEP).ceil() * STEP
        };
        let most = (self.seconds() * SHARE / STEP).floor() * STEP;
        Some(wanted.min(USUAL).min(most)).filter(|&seconds| seconds > 0.0)
    }

    /// A fade-out of `seconds` up to the audible end, for audio that begins with frame `start` of
    /// the song. Silence has none.
    pub fn fade(&self, seconds: f64, start: u64) -> Option<Fade> {
        let end = self.end as f64;
        (self.end > 0).then(|| Fade {
            frame: start,
            end,
            length: (seconds * f64::from(self.rate)).min(end),
        })
    }
}

/// Lowers a song to silence, gently at both ends of the curve, and keeps it silent after that.
pub(super) struct Fade {
    frame: u64,
    end: f64,
    length: f64,
}

impl Stage for Fade {
    fn process(&mut self, block: &mut Block) {
        for pair in block {
            let left = ((self.end - self.frame as f64) / self.length).clamp(0.0, 1.0);
            let gain = (left * FRAC_PI_2).sin().powi(2);
            *pair = pair.map(|sample| sample * gain);
            self.frame += 1;
        }
    }
}

/// The power that nine of ten moments stay below.
fn loud(moments: &[f64]) -> Option<f64> {
    let mut sorted = moments.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted.get(sorted.len() * 9 / 10).copied()
}

fn power(frames: &[[f64; 2]]) -> f64 {
    let sum: f64 = frames.iter().flatten().map(|sample| sample * sample).sum();
    sum / (2 * frames.len()) as f64
}

fn mean(powers: &[f64]) -> f64 {
    powers.iter().sum::<f64>() / powers.len() as f64
}

fn ratio(decibels: f64) -> f64 {
    10_f64.powf(decibels / 10.0)
}
