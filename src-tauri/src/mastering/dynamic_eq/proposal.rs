//! Proposes bands from a recording: ranges that now and then get much louder than the balance the
//! recording usually has. A chorus that raises everything alike proposes nothing.
use super::{DynamicEqBand, DynamicEqBands};
use crate::{
    error::Result,
    mastering::{audio::Block, audio::Source, memo::measured, work::Work},
    stems::dsp::dynamic_eq::{BandSettings, DynamicBand, Response},
};
use std::path::Path;

/// The middles of the ranges that may be proposed. At most one of each group is: booming notes, and
/// harshness below the sibilants, which belong to the de-esser.
const GROUPS: [&[f64]; 2] = [
    &[160.0, 200.0, 250.0, 315.0, 400.0, 500.0],
    &[2_000.0, 2_500.0, 3_150.0, 4_000.0],
];
const Q: f64 = 1.0;
/// Seconds of one measured moment.
const MOMENT: f64 = 0.05;
/// Recordings with fewer moments, five seconds, have no usual balance.
const FEWEST: usize = 100;
/// -120 dBFS stands for silence.
const SILENCE: f64 = 1e-6;
/// Moments this many decibels below the loud ones count as pauses.
const PAUSE_DB: f64 = 25.0;
/// A range may rise this many decibels above its usual distance to the rest before it sticks out.
const TOLERANCE_DB: f64 = 3.0;
/// The threshold leaves this share of the moments with a fitting balance alone.
const SPARED: f64 = 0.98;
/// A range that sticks out less often or less far is not worth a band.
const RAREST: f64 = 0.01;
const LEAST_DB: f64 = 3.0;
/// What the filter takes away per decibel above the threshold, and the most a proposal asks for.
const SLOPE: f64 = 0.65;
const REDUCTION_DB: (f64, f64) = (2.0, 4.0);

/// The bands for the recording in `file`, none for silence and for a steady balance.
pub(super) fn propose(file: &Path, work: &Work) -> Result<DynamicEqBands> {
    let Some(loudness) = measured(file, work)?.loudness else {
        return Ok(DynamicEqBands::NONE);
    };
    let levels = Levels::measure(file, work)?;
    Ok(GROUPS
        .iter()
        .filter_map(|group| levels.loudest(group))
        .map(|excess| excess.band(loudness))
        .collect())
}

/// The highest levels of every moment, in decibels.
struct Levels {
    whole: Vec<f64>,
    ranges: Vec<Range>,
}

/// One range next to the rest of the recording.
struct Range {
    frequency: f64,
    detector: DynamicBand,
    moments: Vec<Moment>,
}

#[derive(Clone, Copy)]
struct Moment {
    level: f64,
    /// How far the range lies above everything outside of it.
    share: f64,
}

/// How far a range sticks out of the recording.
struct Excess {
    frequency: f64,
    /// The level it stays below while its balance fits.
    threshold: f64,
    /// The level its loudest moments reach.
    top: f64,
}

impl Levels {
    fn measure(file: &Path, work: &Work) -> Result<Self> {
        let mut source = Source::open(file)?;
        let rate = f64::from(source.rate);
        let mut levels = Self {
            whole: Vec::new(),
            ranges: (GROUPS.concat().into_iter())
                .filter(|&frequency| frequency < rate * super::HIGHEST)
                .map(|frequency| Range::new(frequency, rate))
                .collect(),
        };
        let length = (MOMENT * rate) as usize;
        let mut block = Block::new();
        let mut waiting = Block::new();
        loop {
            work.check()?;
            source.read(&mut block)?;
            if block.is_empty() {
                return Ok(levels);
            }
            waiting.append(&mut block);
            let complete = waiting.len() / length * length;
            for moment in waiting.drain(..complete).as_slice().chunks(length) {
                levels.add(moment);
            }
        }
    }

    fn add(&mut self, moment: &[[f64; 2]]) {
        let peak = moment.iter().copied().map(peak).fold(0.0, f64::max);
        self.whole.push(decibels(peak));
        self.ranges.iter_mut().for_each(|range| range.add(moment));
    }

    /// The range of `group` that gets the loudest where it sticks out.
    fn loudest(&self, group: &[f64]) -> Option<Excess> {
        let pause = quantile(self.whole.iter().copied(), 0.95)? - PAUSE_DB;
        self.ranges
            .iter()
            .filter(|range| group.contains(&range.frequency))
            .filter_map(|range| {
                let moments = (range.moments.iter().zip(&self.whole))
                    .filter(|(_, whole)| **whole > pause)
                    .map(|(moment, _)| *moment);
                range.excess(&moments.collect::<Vec<_>>())
            })
            .max_by(|a, b| a.top.total_cmp(&b.top))
    }
}

impl Range {
    /// The range is heard through the same detector that later lowers it.
    fn new(frequency: f64, rate: f64) -> Self {
        let settings = BandSettings {
            frequency_hz: frequency,
            threshold_db: 0.0,
            reduction_db: 0.0,
        };
        Self {
            frequency,
            detector: DynamicBand::new(settings, Response::eq(Q), rate),
            moments: Vec::new(),
        }
    }

    fn add(&mut self, frames: &[[f64; 2]]) {
        let (mut level, mut rest) = (0.0_f64, 0.0_f64);
        for pair in frames {
            let range = self.detector.listen(*pair);
            level = level.max(self.detector.envelope());
            rest = rest.max(peak([pair[0] - range[0], pair[1] - range[1]]));
        }
        let level = decibels(level);
        self.moments.push(Moment {
            level,
            share: level - decibels(rest),
        });
    }

    fn excess(&self, moments: &[Moment]) -> Option<Excess> {
        if moments.len() < FEWEST {
            return None;
        }
        let usual = quantile(moments.iter().map(|moment| moment.share), 0.5)?;
        let fits = |moment: &&Moment| moment.share <= usual + TOLERANCE_DB;
        let level = |moment: &Moment| moment.level;
        let threshold = quantile(moments.iter().filter(fits).map(level), SPARED)?;
        let above: Vec<f64> = (moments.iter())
            .filter(|moment| !fits(moment) && moment.level > threshold)
            .map(level)
            .collect();
        let frequent = above.len() as f64 >= RAREST * moments.len() as f64;
        let top = quantile(above, 0.9)?;
        (frequent && top - threshold >= LEAST_DB).then_some(Excess {
            frequency: self.frequency,
            threshold,
            top,
        })
    }
}

impl Excess {
    fn band(&self, loudness: f64) -> DynamicEqBand {
        let (lowest, highest) = DynamicEqBand::THRESHOLD;
        let halves = |value: f64| (value * 2.0).round() / 2.0;
        DynamicEqBand {
            frequency: self.frequency,
            q: Q,
            threshold: halves(self.threshold - loudness).clamp(lowest, highest),
            reduction: halves((self.top - self.threshold) * SLOPE)
                .clamp(REDUCTION_DB.0, REDUCTION_DB.1),
        }
    }
}

fn peak([left, right]: [f64; 2]) -> f64 {
    left.abs().max(right.abs())
}

fn decibels(level: f64) -> f64 {
    20.0 * level.max(SILENCE).log10()
}

/// The value below which the given share of all values lies.
fn quantile(values: impl IntoIterator<Item = f64>, share: f64) -> Option<f64> {
    let mut values: Vec<f64> = values.into_iter().collect();
    values.sort_by(f64::total_cmp);
    let last = values.len().checked_sub(1)?;
    Some(values[(last as f64 * share) as usize])
}
