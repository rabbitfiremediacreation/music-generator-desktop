//! Turns one finished song file into its master.
use super::{
    audio::{Block, Sink, Source},
    chain::{Pass, Stage},
    effect::Insert,
    ending::{Ending, Fade},
    level::{self, Depth},
    plan,
    profile::{Meter, Profile},
    store::{Outcome, Reach},
    tracks,
    work::Work,
    Amount, Options, Spectral, Treatment, Way,
};
use crate::{error::Result, stems::wave::WaveFormat};
use std::path::Path;

/// How often a master reads the whole song before it limits it: to measure it and to correct it.
const PASSES: u64 = 2;
/// An effect reads the whole song once, and its result is measured again.
const INSERT_PASSES: u64 = 2;
/// Deeper limiting of the loudest hundredth of a song is likely heard as distortion or pumping.
const AUDIBLE_LIMITING_DB: f64 = 8.0;
/// A single peak lowered deeper than this is likely heard as a dulled or distorted hit.
const AUDIBLE_PEAK_DB: f64 = 15.0;
/// A loudness target counts as reached this close, in LU.
const REACHED_LU: f64 = 0.5;

pub(crate) struct Measured {
    pub(super) before: Profile,
    pub(super) after: Profile,
    pub(super) depth: Depth,
    /// What the separated tracks got, if there were any.
    pub(super) treatment: Option<Treatment>,
    /// The name of the effect it went through.
    pub(super) effect: Option<String>,
}

impl Measured {
    /// What the library keeps about the finished master.
    pub(crate) fn outcome(&self, options: Options, way: Way) -> Outcome {
        Outcome {
            options,
            way,
            loudness_before: self.before.loudness,
            loudness_after: self.after.loudness,
            true_peak: Some(self.after.true_peak),
            limiting: Some(self.depth.usual),
            deepest: Some(self.depth.deepest),
            audible: self.depth.usual > AUDIBLE_LIMITING_DB || self.depth.deepest > AUDIBLE_PEAK_DB,
            reach: self.reach(options),
            treatment: self.treatment,
            effect: self.effect.clone(),
            fallback: None,
        }
    }

    /// How the master ended up against its loudness target. Silence and audio too quiet to
    /// measure never reach one.
    fn reach(&self, options: Options) -> Option<Reach> {
        let target = options.loudness.level()?.loudness;
        let capped = self.depth.usual >= level::MOST_LIMITING_DB - REACHED_LU / 10.0;
        Some(match self.after.loudness {
            Some(loudness) if (loudness - target).abs() <= REACHED_LU => Reach::Reached,
            Some(loudness) if loudness < target && capped => Reach::Capped,
            _ => Reach::Missed,
        })
    }
}

/// Correct the sound, then set loudness and peaks. With `tracks`, a folder with the separated
/// tracks of the song, they are filtered and mixed first. The plan always follows the original,
/// so it does not work against a mix the listener has chosen. An `insert` gets the corrected song,
/// and loudness and peaks follow what it returns. A fade-out comes last and changes neither the
/// loudness aimed for nor the one measured. `folder` receives the files in between.
pub(crate) fn render(
    source: &Path,
    tracks: Option<&Path>,
    folder: &Path,
    target: &Path,
    options: Options,
    insert: Option<&Insert>,
    work: &Work,
) -> Result<Measured> {
    let Source { frames, rate, .. } = Source::open(source)?;
    let treating = tracks.map(|tracks| tracks::frames(tracks, frames));
    let fade = fade(source, options, 0, work)?;
    let passes = PASSES
        + insert.map_or(0, |_| INSERT_PASSES)
        + level::passes(options)
        + u64::from(fade.is_some());
    work.expect(frames * passes + treating.transpose()?.unwrap_or(0));
    let rate = f64::from(rate);
    let before = measure(source, work)?;
    let treated = tracks
        .map(|tracks| tracks::treat(source, &before, tracks, folder, options, work))
        .transpose()?;
    let (treated, treatment) = treated.unzip();
    let stages = shaping(&before, options, treated.is_some(), 0, rate);
    let shaped = folder.join("shaped.wav");
    let input = treated.as_deref().unwrap_or(source);
    let profile = run(input, stages, Some((&shaped, WaveFormat::Float32)), work)?;
    let (shaped, profile) = match insert {
        Some(insert) => {
            let inserted = folder.join("inserted.wav");
            insert.send(&shaped, &inserted, 0, work)?;
            let profile = measure(&inserted, work)?;
            (inserted, profile)
        }
        None => (shaped, profile),
    };
    let (after, depth) = match fade {
        Some(fade) => {
            let limited = folder.join("limited.wav");
            let master = level::limit(&shaped, &limited, &profile, options, work)?;
            let faded = Some((target, WaveFormat::Pcm24));
            run(&limited, vec![Box::new(fade)], faded, work)?;
            master
        }
        None => level::limit(&shaped, target, &profile, options, work)?,
    };
    Ok(Measured {
        before,
        after,
        depth,
        treatment,
        effect: insert.map(|insert| insert.name.clone()),
    })
}

/// The fade-out that `options` ask for, for audio that begins with frame `start` of the song.
pub(super) fn fade(
    source: &Path,
    options: Options,
    start: u64,
    work: &Work,
) -> Result<Option<Fade>> {
    let Some(seconds) = options.fade() else {
        return Ok(None);
    };
    Ok(Ending::of(source, work)?.fade(seconds, start))
}

/// The stages for the sound of the whole song. Treated tracks already had their spectral filter
/// and the control of the low end.
pub(super) fn shaping(
    before: &Profile,
    options: Options,
    treated: bool,
    start: u64,
    rate: f64,
) -> Vec<Box<dyn Stage>> {
    let options = if treated {
        Options {
            spectral: Spectral::Off,
            low_end: Amount::OFF,
            ..options
        }
    } else {
        options
    };
    plan::stages(before, options, start, rate)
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
