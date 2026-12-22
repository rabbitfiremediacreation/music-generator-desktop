//! Treats the separated tracks of a song and adds only what this changes to the original.
use super::{
    audio::{Block, Sink, Source, BLOCK},
    chain::{Chain, Pass},
    decision::{self, decide, Decision},
    profile::Profile,
    track_plan::ROLES,
    track_settings::Treatment,
    work::Work,
    Options, Spectral,
};
use crate::{
    error::Result,
    stems::{
        resample::{convert, WaveOutput},
        wave::WaveFormat,
    },
};
use std::path::{Path, PathBuf};

/// How often a track is read to change it: once as it is and once to treat it.
const CHANGE_PASSES: u64 = 2;

/// How many frames `treat` reads if it changes every track: each one also to decide what it
/// needs, and in the end the original with its own length.
pub(super) fn frames(tracks: &Path, original: u64) -> Result<u64> {
    let mut sum = original;
    for role in ROLES {
        sum += Source::open(&role.file(tracks))?.frames * (decision::PASSES + CHANGE_PASSES);
    }
    Ok(sum)
}

/// Write the original plus the changes to its tracks into `folder` and tell what each track got.
/// Neutral tracks change nothing, and everything above the range of the separation stays as it
/// was. `song` is what `source` measures. Reports tracks it leaves out to `work`.
pub(super) fn treat(
    source: &Path,
    song: &Profile,
    tracks: &Path,
    folder: &Path,
    options: Options,
    work: &Work,
) -> Result<(PathBuf, Treatment)> {
    let decisions = decide(tracks, song, options, work)?;
    let treated = apply(
        source,
        tracks,
        folder,
        &decisions,
        options.spectral,
        Cut::default(),
        work,
    )?;
    Ok((treated, decision::treatment(&decisions)))
}

/// Which part of the whole tracks a file holds, in frames.
#[derive(Clone, Copy, Default)]
pub(super) struct Cut {
    /// Where it begins in the whole track.
    pub start: u64,
    /// How many of its first frames only let the stages settle and are left out.
    pub lead: u64,
}

/// Like `treat`, with decisions that were made before, possibly on longer tracks, of which
/// `tracks` holds the part `cut`.
pub(super) fn apply(
    source: &Path,
    tracks: &Path,
    folder: &Path,
    decisions: &[Decision],
    spectral: Spectral,
    cut: Cut,
    work: &Work,
) -> Result<PathBuf> {
    let Source { rate, .. } = Source::open(source)?;
    let changes = folder.join("changes.wav");
    let resampled = folder.join("resampled.wav");
    let treated = folder.join("treated.wav");
    let frames = write_changes(tracks, &changes, decisions, spectral, cut, work)?;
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

/// Sum up treated minus raw for all tracks after the lead of `cut` and return the length
/// in frames.
fn write_changes(
    tracks: &Path,
    target: &Path,
    decisions: &[Decision],
    spectral: Spectral,
    cut: Cut,
    work: &Work,
) -> Result<u64> {
    let Source { frames, rate, .. } = Source::open(&ROLES[0].file(tracks))?;
    let mut changed = Vec::new();
    for decision in decisions {
        let file = decision.role.file(tracks);
        let stages = decision.stages(spectral, cut.start, f64::from(rate));
        if !stages.is_empty() || decision.level != 1.0 {
            changed.push(Track {
                raw: Pass::open(&file, Vec::new(), work)?,
                treated: Pass::open(&file, stages, work)?,
                level: decision.level,
            });
        } else {
            work.skip(Source::open(&file)?.frames * CHANGE_PASSES);
        }
    }
    let length = frames.saturating_sub(cut.lead);
    let mut sink = Sink::create(target, WaveFormat::Float32, length, rate, 2)?;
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
        let skipped = cut.lead.saturating_sub(first).min(sum.len() as u64) as usize;
        sink.write(&sum[skipped..])?;
    }
    sink.finish()?;
    Ok(length)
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
