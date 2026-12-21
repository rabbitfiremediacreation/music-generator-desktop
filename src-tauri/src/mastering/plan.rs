//! Decides how much of each correction a song needs. Songs that already fit stay as they are.
use super::{
    audio::Block,
    booming::Booming,
    chain::Stage,
    deesser,
    profile::Profile,
    resonance::{Resonance, Settings},
    transients::Shaper,
    width::Width,
    Options, Spectral,
};
use crate::{
    signal::biquad::{eq, Band, Biquad},
    stems::{dsp::dynamics::Dynamics, mix::DynamicsSettings},
};

/// Songs with less distance between loudness and peaks are dense enough.
const DENSE: f64 = 10.0;

/// The stages that bring the whole song closer to the sound of its preset. The shelf for presence
/// already reaches into the air, so only the rest of the air is corrected on its own. The hits are
/// shaped last, right before the limiter.
pub(super) fn stages(profile: &Profile, options: Options, rate: f64) -> Vec<Box<dyn Stage>> {
    let Some(loudness) = profile.loudness else {
        return Vec::new();
    };
    let target = options.preset.target();
    let presence = target.presence.gain(profile.presence);
    let air = target.air.gain(profile.air + presence);
    let mut stages = equalizer(
        &[
            (Band::Low, 90.0, target.bass.gain(profile.bass)),
            (Band::Mid, 300.0, target.warmth.gain(profile.warmth)),
            (Band::High, 5_000.0, presence),
            (Band::High, 10_000.0, air),
        ],
        rate,
    );
    stages.extend(Width::stage(target.side.gain(profile.side), profile, rate));
    stages.extend(Booming::stage(options.spectral.settings(), rate));
    stages.extend(Resonance::stage(options.spectral.settings(), rate));
    if profile.true_peak - loudness > DENSE {
        stages.push(Box::new(Compression::new(
            loudness + target.threshold,
            target.ratio,
            GLUE_MS,
            0.0,
            rate,
        )));
    }
    stages.extend(Shaper::stage(target.impact.propose(profile), rate));
    stages
}

/// One filter for every gain that is not zero.
pub(super) fn equalizer(bands: &[(Band, f64, f64)], rate: f64) -> Vec<Box<dyn Stage>> {
    bands
        .iter()
        .filter(|(_, _, gain)| *gain != 0.0)
        .map(|(band, frequency, gain)| {
            Box::new(Biquad::new(eq(*band, *frequency, *gain, rate))) as Box<dyn Stage>
        })
        .collect()
}

/// Slow, gentle compression of the whole song that leaves the attack of every sound alone.
pub(super) const GLUE_MS: (f64, f64) = (20.0, 200.0);

/// A compressor with a soft knee. `makeup` restores in decibels what it takes away.
pub(super) struct Compression(Dynamics);

impl Compression {
    pub fn new(
        threshold_db: f64,
        ratio: f64,
        (attack_ms, release_ms): (f64, f64),
        makeup: f64,
        rate: f64,
    ) -> Self {
        let settings = DynamicsSettings {
            threshold_db: Some(threshold_db),
            ratio: Some(ratio),
            attack_ms: Some(attack_ms),
            release_ms: Some(release_ms),
            knee_db: Some(6.0),
            makeup_db: Some(makeup),
            mix: Some(100.0),
            ..DynamicsSettings::default()
        };
        Self(Dynamics::new(0.0, 0.0, settings, rate))
    }
}

impl Stage for Compression {
    fn process(&mut self, block: &mut Block) {
        block.iter_mut().for_each(|pair| self.0.compress(pair));
    }
}

impl Spectral {
    pub(crate) fn settings(self) -> Option<Settings> {
        match self {
            Self::Off => None,
            Self::Gentle => Some(Settings {
                tonal_threshold: 10.0,
                broad_threshold: 5.0,
                slope: 0.6,
                limit: 4.0,
            }),
            Self::Strong => Some(Settings {
                tonal_threshold: 8.0,
                broad_threshold: 3.5,
                slope: 0.8,
                limit: 8.0,
            }),
        }
    }

    /// The de-esser of separated vocals. Only "Strong" has one.
    pub(super) fn deesser(self) -> Option<deesser::Settings> {
        (self == Self::Strong).then_some(deesser::Settings {
            threshold: -8.0,
            ratio: 3.0,
            limit: 6.0,
        })
    }
}
