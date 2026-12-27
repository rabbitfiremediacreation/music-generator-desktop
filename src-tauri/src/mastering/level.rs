//! Brings the shaped song to its loudness and keeps its peaks below the ceiling.
use super::{
    audio::{Block, Source},
    chain::Stage,
    maximizer::{self, CEILING_DB, PEAK_DB},
    profile::Profile,
    reach::{self, reach, Reached},
    render::run,
    work::Work,
    Options,
};
use crate::{error::Result, signal::biquad::amplitude, stems::wave::WaveFormat};
use std::path::Path;

/// The most gain in decibels for the loudness of a preset.
const MOST_GAIN: f64 = 12.0;
/// Smaller differences in loudness are left alone.
const AUDIBLE_DB: f64 = 0.2;
/// No loudness target pushes the loudest hundredth of a song deeper, in decibels.
pub(super) const MOST_LIMITING_DB: f64 = 12.0;
/// A master corrected for its peaks stays this far below the limit, in decibels.
const PEAK_MARGIN_DB: f64 = 0.05;

/// How far the limiting lowered the song in decibels. Both values are estimates from the peaks of
/// the shaped song and the gain: for the loudest hundredth of its 10 ms windows and its highest peak.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Depth {
    pub usual: f64,
    pub deepest: f64,
}

/// Raise the shaped file to its loudness and write it with its peaks below the promised limit.
/// A loudness target takes as many passes as it needs, the preset one. Should the peaks still
/// rise above the limit, one more pass lowers the whole master, and the search judges every try
/// by the loudness it keeps after that. Returns the measured master.
pub(super) fn limit(
    shaped: &Path,
    target: &Path,
    profile: &Profile,
    options: Options,
    work: &Work,
) -> Result<(Profile, Depth)> {
    let Source { frames, rate, .. } = Source::open(shaped)?;
    let level = options.loudness.level();
    let peak = level.map_or(PEAK_DB, |level| level.peak);
    let ceiling = maximizer::ceiling(peak);
    let pass = |gain: f64, trim: f64| {
        let mut stages =
            options
                .maximizer
                .stages(amplitude(gain), amplitude(ceiling), f64::from(rate));
        if trim < 0.0 {
            stages.push(Box::new(Trim(amplitude(trim))));
        }
        run(shaped, stages, Some((target, WaveFormat::Pcm24)), work)
    };
    let (gain, after, tries) = match (level, profile.loudness) {
        (Some(level), Some(loudness)) => {
            let most = ceiling + MOST_LIMITING_DB - profile.usual_peak;
            let Reached {
                gain,
                profile,
                tries,
            } = reach(level.loudness, loudness, most, |gain| {
                pass(gain, 0.0).map(|profile| trimmed(profile, peak))
            })?;
            (gain, profile, tries)
        }
        _ => {
            let gain = gain(profile, options);
            (gain, pass(gain, 0.0)?, 1)
        }
    };
    let correction = trim(&after, peak);
    let (after, tries) = if correction < 0.0 {
        (pass(gain, correction)?, tries + 1)
    } else {
        (after, tries)
    };
    work.skip(frames * passes(options).saturating_sub(tries));
    let depth = |peak: f64| (peak + gain - ceiling).max(0.0);
    Ok((
        after,
        Depth {
            usual: depth(profile.usual_peak),
            deepest: depth(profile.true_peak),
        },
    ))
}

/// How many times the limiter may read the whole song, including a pass that corrects its peaks.
pub(super) fn passes(options: Options) -> u64 {
    options.loudness.level().map_or(1, |_| reach::TRIES) + 1
}

/// The decibels that bring the peaks of a limited master below `peak`, or zero if they are.
fn trim(limited: &Profile, peak: f64) -> f64 {
    match limited.true_peak - peak {
        excess if excess > 0.0 => -excess - PEAK_MARGIN_DB,
        _ => 0.0,
    }
}

/// A limited master with the loudness it keeps once its peaks are trimmed below `peak`.
fn trimmed(limited: Profile, peak: f64) -> Profile {
    let trim = trim(&limited, peak);
    Profile {
        loudness: limited.loudness.map(|loudness| loudness + trim),
        ..limited
    }
}

/// Lowers a whole master whose peaks rose above the promised limit between the samples.
struct Trim(f64);

impl Stage for Trim {
    fn process(&mut self, block: &mut Block) {
        for pair in block {
            *pair = pair.map(|sample| sample * self.0);
        }
    }
}

/// Reach the target without pressing the peaks into the limiter.
pub(super) fn gain(profile: &Profile, options: Options) -> f64 {
    let Some(loudness) = profile.loudness else {
        return 0.0;
    };
    let target = options.maximizer.raise(options.preset.target());
    let room = CEILING_DB + target.limiting - profile.usual_peak;
    let gain = (target.loudness - loudness)
        .min(room.max(0.0))
        .min(MOST_GAIN);
    if gain.abs() < AUDIBLE_DB {
        0.0
    } else {
        gain
    }
}
