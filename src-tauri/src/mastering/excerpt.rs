//! A short passage of a song and of its tracks, cut at the same moment.
use super::{
    audio::{Block, Sink, Source},
    work::Work,
};
use crate::{error::Result, stems::wave::WaveFormat};
use std::{ops::Range, path::Path};
use tokio_util::sync::CancellationToken;

/// Long enough for a chorus, short enough to prepare in a few seconds.
pub(super) const SECONDS: u64 = 20;

/// The whole second at which the loudest `SECONDS` of the file begin. Whole seconds hold a whole
/// number of frames at every rate, so tracks with another rate can be cut at the same moment.
pub(super) fn loudest(source: &Path, work: &Work) -> Result<u64> {
    let powers = second_powers(source, work)?;
    let window = (SECONDS as usize).min(powers.len()).max(1);
    let sums = powers
        .windows(window)
        .map(|seconds| seconds.iter().sum::<f64>());
    Ok(sums
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(0, |(start, _)| start as u64))
}

/// Cut the loudest passage of `source` into `target`. Gives its first frame.
pub(crate) fn cut_loudest(source: &Path, target: &Path, cancel: &CancellationToken) -> Result<u64> {
    let work = Work::new(cancel.clone());
    let rate = u64::from(Source::open(source)?.rate);
    let start = loudest(source, &work)? * rate;
    cut(source, target, start..start + SECONDS * rate, &work)?;
    Ok(start)
}

/// The summed power of both channels in every complete second.
fn second_powers(source: &Path, work: &Work) -> Result<Vec<f64>> {
    let mut source = Source::open(source)?;
    let rate = u64::from(source.rate);
    let (mut block, mut powers, mut frame, mut sum) = (Block::new(), Vec::new(), 0, 0.0);
    loop {
        work.check()?;
        source.read(&mut block)?;
        if block.is_empty() {
            return Ok(powers);
        }
        for [left, right] in &block {
            sum += left * left + right * right;
            frame += 1;
            if frame % rate == 0 {
                powers.push(std::mem::take(&mut sum));
            }
        }
    }
}

/// Copy the frames in `range` of `source` into `target`, fewer at the end of the file.
pub(super) fn cut(source: &Path, target: &Path, range: Range<u64>, work: &Work) -> Result<()> {
    let mut source = Source::open(source)?;
    let first = range.start.min(source.frames);
    let frames = range.end.clamp(first, source.frames) - first;
    let mut sink = Sink::create(target, WaveFormat::Float32, frames, source.rate, 2)?;
    let (mut block, mut position) = (Block::new(), 0);
    while position < first + frames {
        work.check()?;
        source.read(&mut block)?;
        let from = first.saturating_sub(position).min(block.len() as u64) as usize;
        let to = (first + frames - position).min(block.len() as u64) as usize;
        sink.write(&block[from..to])?;
        position += block.len() as u64;
    }
    sink.finish()
}
