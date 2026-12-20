//! Treats the separated tracks of a song and adds only what this changes to the original.
use super::{
    audio::{Block, Sink, Source, BLOCK},
    chain::{Chain, Pass},
    render::measure,
    track_plan::ROLES,
    work::Work,
    Options,
};
use crate::{
    error::Result,
    signal::biquad::amplitude,
    stems::{
        resample::{convert, WaveOutput},
        wave::WaveFormat,
    },
};
use std::path::{Path, PathBuf};

/// How often this reads the whole song: every track to measure it and twice to change it,
/// then the original. Unchanged tracks take less.
pub(super) const PASSES: u64 = 3 * ROLES.len() as u64 + 1;

/// Write the original plus the changes to its tracks into `folder`. Neutral tracks change nothing,
/// and everything above the range of the separation stays as it was.
pub(super) fn treat(
    source: &Path,
    tracks: &Path,
    folder: &Path,
    options: Options,
    work: &Work,
) -> Result<PathBuf> {
    let Source { rate, .. } = Source::open(source)?;
    let changes = folder.join("changes.wav");
    let resampled = folder.join("resampled.wav");
    let treated = folder.join("treated.wav");
    let frames = write_changes(tracks, &changes, options, work)?;
    let output = WaveOutput {
        rate,
        channels: 2,
        format: WaveFormat::Float32,
        clip_ceiling: None,
        finish: Chain::default(),
    };
    convert(&changes, &resampled, frames, output, &work.cancel, |_| {})?;
    std::fs::remove_file(changes)?;
    add(source, &resampled, &treated, work)?;
    std::fs::remove_file(resampled)?;
    Ok(treated)
}

/// One track next to its treated version, which is then played at another level.
struct Track<'a> {
    raw: Pass<'a>,
    treated: Pass<'a>,
    level: f64,
}

/// Sum up treated minus raw for all tracks and return the length in frames.
fn write_changes(tracks: &Path, target: &Path, options: Options, work: &Work) -> Result<u64> {
    let files = ROLES.map(|role| tracks.join(format!("{}.wav", role.name())));
    let Source { frames, rate, .. } = Source::open(&files[0])?;
    let mut changed = Vec::new();
    for (role, file) in ROLES.into_iter().zip(&files) {
        let profile = measure(file, work)?;
        let stages = role.stages(&profile, options.spectral, f64::from(rate));
        let level = amplitude(role.level(options.mix));
        if !stages.is_empty() || level != 1.0 {
            changed.push(Track {
                raw: Pass::open(file, Vec::new(), work)?,
                treated: Pass::open(file, stages, work)?,
                level,
            });
        }
    }
    let mut sink = Sink::create(target, WaveFormat::Float32, frames, rate, 2)?;
    let (mut sum, mut raw, mut treated) = (Block::new(), Block::new(), Block::new());
    for first in (0..frames).step_by(BLOCK) {
        sum.clear();
        sum.resize((frames - first).min(BLOCK as u64) as usize, [0.0; 2]);
        for track in &mut changed {
            track.raw.read(&mut raw)?;
            track.treated.read(&mut treated)?;
            for ((sum, raw), treated) in sum.iter_mut().zip(&raw).zip(&treated) {
                *sum = [0, 1].map(|side| sum[side] + treated[side] * track.level - raw[side]);
            }
        }
        sink.write(&sum)?;
    }
    sink.finish()?;
    Ok(frames)
}

/// Both files share rate and start. Rounding may make the changes a frame shorter or longer.
fn add(source: &Path, changes: &Path, target: &Path, work: &Work) -> Result<()> {
    let Source {
        frames,
        rate,
        channels,
        ..
    } = Source::open(source)?;
    let mut source = Pass::open(source, Vec::new(), work)?;
    let mut changes = Source::open(changes)?;
    let mut sink = Sink::create(target, WaveFormat::Float32, frames, rate, channels)?;
    let (mut block, mut change) = (Block::new(), Block::new());
    for _ in (0..frames).step_by(BLOCK) {
        source.read(&mut block)?;
        changes.read(&mut change)?;
        for (pair, change) in block.iter_mut().zip(&change) {
            *pair = [pair[0] + change[0], pair[1] + change[1]];
        }
        sink.write(&block)?;
    }
    sink.finish()
}
