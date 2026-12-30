//! Decides how much of each correction a song needs. Songs that already fit stay as they are.
use super::{
    audio::Block,
    booming::Booming,
    chain::Stage,
    deesser, exciter,
    exciter::Exciter,
    goal::Goal,
    low_end::{LowEnd, Settings as LowEndSettings},
    profile::Profile,
    proposal::Measure,
    resonance::{Resonance, Settings},
    transients::{Shaper, Transients},
    width::Width,
    Options, Preset, Spectral,
};
use crate::{
    signal::biquad::{eq, Band, Biquad},
    stems::{dsp::dynamics::Dynamics, mix::DynamicsSettings},
};

/// Songs with less distance between loudness and peaks are dense enough.
const DENSE: f64 = 10.0;

/// The stages that bring the whole song closer to the target curve of its style and the sound of
/// its preset. The low end is evened out first and the dynamic equalizer follows, both on the song
/// as it was measured. The exciter comes next: it hears no harshness that was just lowered, and
/// everything after it treats its harmonics like the rest of the song. The hits are shaped last, so
/// that no compressor softens them again. Only the optimization for TikTok comes between them and
/// the limiter. A song too quiet to measure gets nothing but that optimization. They hear the song
/// from frame `start` on.
pub(super) fn stages(
    profile: &Profile,
    options: Options,
    start: u64,
    rate: f64,
) -> Vec<Box<dyn Stage>> {
    let Some(loudness) = profile.loudness else {
        return options.tiktok.stages(rate);
    };
    let target = options.preset.target();
    let goal = options.goal(profile);
    let [bass, warmth, presence, air] = balance(profile, options.preset, &goal);
    let mut stages: Vec<_> = LowEnd::stage(LowEndSettings::new(profile, options), start, rate)
        .into_iter()
        .collect();
    stages.extend(options.dynamic_eq.song.stage(Some(loudness), rate));
    stages.extend(Exciter::stage(
        exciter::gain(profile, options.exciter),
        rate,
    ));
    stages.extend(equalizer(
        &[
            (Band::Low, 90.0, bass),
            (Band::Mid, 300.0, warmth),
            (Band::High, 5_000.0, presence),
            (Band::High, 10_000.0, air),
        ],
        rate,
    ));
    if options.tiktok.widens() {
        stages.extend(Width::stage(
            options.side().gain(profile.side),
            profile,
            rate,
        ));
    }
    stages.extend(Booming::stage(options.spectral.settings(), rate));
    stages.extend(Resonance::stage(options.spectral.settings(), rate));
    if compresses(profile) {
        stages.push(Box::new(Compression::new(
            loudness + target.threshold,
            target.ratio,
            GLUE_MS,
            0.0,
            rate,
        )));
    }
    stages.extend(Shaper::stage(hits(profile, options), rate));
    stages.extend(options.tiktok.stages(rate));
    stages
}

/// How the hits of the whole song change: as its preset aims for, plus what the listener chose.
pub(super) fn hits(profile: &Profile, options: Options) -> Transients {
    options.preset.target().impact.propose(profile) + options.transients
}

/// Whether the song leaves room for the bus compressor.
pub(super) fn compresses(profile: &Profile) -> bool {
    profile
        .loudness
        .is_some_and(|level| profile.true_peak - level > DENSE)
}

/// Gains for bass, warmth, presence and air, as `preset` and `goal` aim for them. The shelf for
/// presence already reaches into the air, so only the rest of the air is corrected on its own.
pub(super) fn balance(profile: &Profile, preset: Preset, goal: &Goal) -> [f64; 4] {
    let target = preset.target();
    let presence = goal.sum(target.presence, Measure::Presence, profile);
    [
        goal.sum(target.bass, Measure::Bass, profile),
        goal.sum(target.warmth, Measure::Warmth, profile),
        presence,
        goal.rest(target.air, Measure::Air, profile, presence),
    ]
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
