//! How much loudness the compressor of a track takes away, so it can give it back.
use super::{
    audio::{Block, Source},
    chain::Chain,
    dynamic_eq::DynamicEqBands,
    loudness::Loudness,
    low_end::{LowEnd, Settings},
    profile::Profile,
    track_plan::{compressor, tone},
    track_settings::TrackSettings,
    work::Work,
};
use crate::error::Result;
use std::path::Path;

/// Decibels between the track with only its equalizer and the track with equalizer and compressor.
/// The equalizer is meant to change the loudness, the compressor is not. Both hear the track after
/// the control of its low end and the dynamic equalizer.
pub(super) fn makeup(
    file: &Path,
    profile: &Profile,
    settings: &TrackSettings,
    low_end: Option<Settings>,
    dynamic_eq: DynamicEqBands,
    work: &Work,
) -> Result<f64> {
    let mut source = Source::open(file)?;
    let rate = f64::from(source.rate);
    let mut stages: Vec<_> = LowEnd::stage(low_end, 0, rate).into_iter().collect();
    stages.extend(dynamic_eq.stage(profile.loudness, rate));
    stages.extend(tone(settings, rate));
    let mut equalizer = Chain::new(stages);
    let mut compressor = Chain::new(
        compressor(profile, settings, 0.0, rate)
            .into_iter()
            .collect(),
    );
    let [mut before, mut after] = [(); 2].map(|_| Loudness::new(rate, 2));
    let mut block = Block::new();
    loop {
        source.read(&mut block)?;
        work.advance(block.len())?;
        if block.is_empty() {
            break;
        }
        equalizer.process(&mut block);
        before.add(&block);
        compressor.process(&mut block);
        after.add(&block);
    }
    Ok(match (before.integrated(), after.integrated()) {
        (Some(before), Some(after)) => before - after,
        _ => 0.0,
    })
}
