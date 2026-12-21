//! Brings the shaped song to its loudness and keeps its peaks below the ceiling.
use super::{
    audio::Source,
    maximizer::{self, CEILING_DB},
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
const MOST_LIMITING_DB: f64 = 12.0;

/// Raise the shaped file to its loudness and write it with its peaks below the ceiling. A loudness
/// target takes as many passes as it needs, the preset one. Returns the measured master and how
/// far the loudest hundredth of the song was lowered, in decibels.
pub(super) fn limit(
    shaped: &Path,
    target: &Path,
    profile: &Profile,
    options: Options,
    work: &Work,
) -> Result<(Profile, f64)> {
    let Source { frames, rate, .. } = Source::open(shaped)?;
    let level = options.loudness.level();
    let ceiling = level.map_or(CEILING_DB, |level| maximizer::ceiling(level.peak));
    let pass = |gain: f64| {
        let stages = options
            .maximizer
            .stages(amplitude(gain), amplitude(ceiling), f64::from(rate));
        run(shaped, stages, Some((target, WaveFormat::Pcm24)), work)
    };
    let (gain, after, tries) = match (level, profile.loudness) {
        (Some(level), Some(loudness)) => {
            let most = ceiling + MOST_LIMITING_DB - profile.usual_peak;
            let Reached {
                gain,
                profile,
                tries,
            } = reach(level.loudness, loudness, most, pass)?;
            (gain, profile, tries)
        }
        _ => {
            let gain = gain(profile, options);
            (gain, pass(gain)?, 1)
        }
    };
    work.skip(frames * (passes(options) - tries));
    Ok((after, limiting(profile, gain, ceiling)))
}

/// How many times the limiter may read the whole song.
pub(super) fn passes(options: Options) -> u64 {
    options.loudness.level().map_or(1, |_| reach::TRIES)
}

/// How far `gain` pushes the loudest hundredth of the shaped song beyond the ceiling, in decibels.
fn limiting(profile: &Profile, gain: f64, ceiling: f64) -> f64 {
    (profile.usual_peak + gain - ceiling).max(0.0)
}

/// Reach the target without pressing the peaks into the limiter.
fn gain(profile: &Profile, options: Options) -> f64 {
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
