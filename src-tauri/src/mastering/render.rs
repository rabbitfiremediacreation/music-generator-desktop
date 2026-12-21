//! Turns one finished song file into its master.
use super::{
    audio::{Block, Sink, Source},
    chain::{Pass, Stage},
    level, plan,
    profile::{Meter, Profile},
    store::Outcome,
    tracks,
    work::Work,
    Options, Spectral, Way,
};
use crate::{error::Result, stems::wave::WaveFormat};
use std::path::Path;

/// How often a master reads the whole song before it limits it: to measure it and to correct it.
const PASSES: u64 = 2;
/// Deeper limiting of the loudest hundredth of a song is likely heard as distortion or pumping.
const AUDIBLE_LIMITING_DB: f64 = 8.0;
/// A loudness target counts as reached this close, in LU.
const REACHED_LU: f64 = 0.5;

pub(crate) struct Measured {
    pub(super) before: Profile,
    pub(super) after: Profile,
    /// How far the limiter lowered the loudest hundredth of the song, in decibels.
    pub(super) limiting: f64,
}

impl Measured {
    /// What the library keeps about the finished master.
    pub(crate) fn outcome(&self, options: Options, way: Way) -> Outcome {
        let reached = options.loudness.level().map(|level| {
            self.after
                .loudness
                .is_none_or(|loudness| (loudness - level.loudness).abs() <= REACHED_LU)
        });
        Outcome {
            options,
            way,
            loudness_before: self.before.loudness,
            loudness_after: self.after.loudness,
            true_peak: Some(self.after.true_peak),
            limiting: Some(self.limiting),
            audible: self.limiting > AUDIBLE_LIMITING_DB,
            reached,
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
    work: &Work,
) -> Result<Measured> {
    let Source { frames, rate, .. } = Source::open(source)?;
    let treating = tracks.map(|tracks| tracks::frames(tracks, frames));
    work.expect(frames * (PASSES + level::passes(options)) + treating.transpose()?.unwrap_or(0));
    let rate = f64::from(rate);
    let before = measure(source, work)?;
    let treated = tracks
        .map(|tracks| tracks::treat(source, tracks, folder, options, work))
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
    let profile = run(input, stages, Some((&shaped, WaveFormat::Float32)), work)?;
    let (after, limiting) = level::limit(&shaped, target, &profile, options, work)?;
    Ok(Measured {
        before,
        after,
        limiting,
    })
}

pub(super) fn measure(source: &Path, work: &Work) -> Result<Profile> {
    run(source, Vec::new(), None, work)
}

/// Send a file through the stages, measure the result and optionally write it.
pub(super) fn run(
    source: &Path,
    stages: Vec<Box<dyn Stage>>,
    target: Option<(&Path, WaveFormat)>,
    work: &Work,
) -> Result<Profile> {
    let Source {
        frames,
        rate,
        channels,
        ..
    } = Source::open(source)?;
    let mut pass = Pass::open(source, stages, work)?;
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
