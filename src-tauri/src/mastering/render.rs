//! Turns one finished song file into its master.
use super::{
    audio::{Block, Sink, Source},
    chain::{Pass, Stage},
    limiter::Limiter,
    plan,
    profile::{Meter, Profile},
    store::Outcome,
    tracks, Options, Spectral, Way,
};
use crate::{error::Result, signal::biquad::amplitude, stems::wave::WaveFormat};
use std::path::Path;
use tokio_util::sync::CancellationToken;

const MOST_GAIN: f64 = 12.0;
/// Leaves room for what the peak estimate misses below the promised -1 dBTP.
const CEILING_DB: f64 = -1.2;
/// Smaller differences in loudness are left alone.
const AUDIBLE_DB: f64 = 0.2;

pub(crate) struct Measured {
    pub(super) before: Profile,
    pub(super) after: Profile,
}

impl Measured {
    /// What the library keeps about the finished master.
    pub(crate) fn outcome(&self, options: Options, way: Way) -> Outcome {
        Outcome {
            options,
            way,
            loudness_before: self.before.loudness,
            loudness_after: self.after.loudness,
        }
    }
}

/// Correct the sound, then set loudness and peaks. With `tracks`, a folder with the separated
/// tracks of the song, they are filtered and mixed first. The plan always follows the original,
/// so it does not work against a mix the listener has chosen. `folder` receives the files in between.
pub(crate) fn render(
    source: &Path,
    tracks: Option<&Path>,
    folder: &Path,
    target: &Path,
    options: Options,
    cancel: &CancellationToken,
) -> Result<Measured> {
    let rate = f64::from(Source::open(source)?.rate);
    let before = measure(source, cancel)?;
    let treated = tracks
        .map(|tracks| tracks::treat(source, tracks, folder, options, cancel))
        .transpose()?;
    let spectral = match treated {
        Some(_) => Spectral::Off,
        None => options.spectral,
    };
    let stages = plan::stages(
        &before,
        Options {
            spectral,
            ..options
        },
        rate,
    );
    let shaped = folder.join("shaped.wav");
    let input = treated.as_deref().unwrap_or(source);
    let profile = run(input, stages, Some((&shaped, WaveFormat::Float32)), cancel)?;
    let limiter = Limiter::new(
        amplitude(gain(&profile, options)),
        amplitude(CEILING_DB),
        rate,
    );
    let after = run(
        &shaped,
        vec![Box::new(limiter)],
        Some((target, WaveFormat::Pcm24)),
        cancel,
    )?;
    Ok(Measured { before, after })
}

/// Reach the target without pressing the peaks into the limiter.
fn gain(profile: &Profile, options: Options) -> f64 {
    let Some(loudness) = profile.loudness else {
        return 0.0;
    };
    let target = options.preset.target();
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

pub(super) fn measure(source: &Path, cancel: &CancellationToken) -> Result<Profile> {
    run(source, Vec::new(), None, cancel)
}

/// Send a file through the stages, measure the result and optionally write it.
fn run(
    source: &Path,
    stages: Vec<Box<dyn Stage>>,
    target: Option<(&Path, WaveFormat)>,
    cancel: &CancellationToken,
) -> Result<Profile> {
    let Source {
        frames,
        rate,
        channels,
        ..
    } = Source::open(source)?;
    let mut pass = Pass::open(source, stages, cancel)?;
    let mut meter = Meter::new(f64::from(rate), channels);
    let mut sink = target
        .map(|(path, format)| Sink::create(path, format, frames, rate, channels))
        .transpose()?;
    let mut block = Block::new();
    loop {
        pass.read(&mut block)?;
        if block.is_empty() {
            break;
        }
        meter.add(&block);
        if let Some(sink) = &mut sink {
            sink.write(&block)?;
        }
    }
    sink.map_or(Ok(()), Sink::finish)?;
    Ok(meter.finish())
}
