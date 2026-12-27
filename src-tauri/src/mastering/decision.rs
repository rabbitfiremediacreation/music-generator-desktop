//! What happens to each separated track. It is decided on the whole track, so that a passage
//! sounds like the same passage of the master.
use super::{
    audio::Source,
    chain::Stage,
    deesser::{self, Deesser},
    dynamic_eq::DynamicEqBands,
    low_end::{LowEnd, Settings as LowEndSettings},
    makeup::makeup,
    memo::measured,
    profile::Profile,
    proposal::propose,
    track_plan::{silent, Role, ROLES},
    track_settings::{TrackSettings, Treatment},
    work::Work,
    Options,
};
use crate::{error::Result, signal::biquad::amplitude};
use std::path::Path;

/// How often deciding reads a track: to measure it and to find the makeup of its compressor.
pub(super) const PASSES: u64 = 2;

pub(super) struct Decision {
    pub role: Role,
    profile: Profile,
    /// Missing for a track that only holds what leaked from the others.
    settings: Option<TrackSettings>,
    makeup: f64,
    /// Only for the bass, which carries the low end next to the kick.
    low_end: Option<LowEndSettings>,
    dynamic_eq: DynamicEqBands,
    deesser: Option<deesser::Settings>,
    pub level: f64,
}

impl Decision {
    /// The stages for the track from its frame `start` on.
    pub fn stages(&self, options: Options, start: u64, rate: f64) -> Vec<Box<dyn Stage>> {
        self.settings.map_or_else(Vec::new, |settings| {
            let mut stages: Vec<_> = LowEnd::stage(self.low_end.clone(), start, rate)
                .into_iter()
                .collect();
            stages.extend(self.dynamic_eq.stage(self.profile.loudness, rate));
            stages.extend(
                self.role
                    .stages(&self.profile, &settings, self.makeup, options, rate),
            );
            stages.extend(Deesser::stage(self.deesser, rate));
            stages
        })
    }

    /// The release of the compressor of the track in milliseconds, if it has one.
    pub fn release_ms(&self) -> Option<f64> {
        self.settings
            .map(|settings| settings.compressor)
            .filter(|compressor| compressor.active())
            .map(|compressor| compressor.release_ms)
    }
}

/// Measure every track in `tracks` and take the settings of the listener or the proposal. The low
/// end is judged by the whole `song`.
pub(super) fn decide(
    tracks: &Path,
    song: &Profile,
    options: Options,
    work: &Work,
) -> Result<Vec<Decision>> {
    let low_end = LowEndSettings::new(song, options);
    ROLES
        .into_iter()
        .map(|role| {
            let low_end = low_end.clone().filter(|_| role == Role::Bass);
            decide_track(role, &role.file(tracks), low_end, options, work)
        })
        .collect()
}

fn decide_track(
    role: Role,
    file: &Path,
    low_end: Option<LowEndSettings>,
    options: Options,
    work: &Work,
) -> Result<Decision> {
    let profile = measured(file, work)?;
    let settings = (!silent(&profile)).then(|| {
        role.settings(&options.treatment)
            .unwrap_or_else(|| proposal(role, &profile, options))
    });
    let dynamic_eq = options.dynamic_eq.track(role);
    let makeup = match &settings {
        Some(settings) if settings.compressor.active() => {
            makeup(file, &profile, settings, low_end.clone(), dynamic_eq, work)?
        }
        _ => {
            work.skip(Source::open(file)?.frames);
            0.0
        }
    };
    Ok(Decision {
        role,
        profile,
        settings,
        makeup,
        low_end,
        dynamic_eq,
        deesser: deesser(role, options),
        level: amplitude(role.level(options.mix)),
    })
}

/// Only sung vocals get the de-esser of the spectral filter. The vocal track of a song that was
/// requested without vocals holds what leaked from the instruments, hi-hats for example.
fn deesser(role: Role, options: Options) -> Option<deesser::Settings> {
    options
        .spectral
        .deesser()
        .filter(|_| role == Role::Vocals && !options.instrumental)
}

/// The settings every track got, as the result of a master keeps them.
pub(super) fn treatment(decisions: &[Decision]) -> Treatment {
    collect(|role| {
        decisions
            .iter()
            .find(|decision| decision.role == role)
            .and_then(|decision| decision.settings)
    })
}

/// What the app proposes for every track in `tracks` that is not silent.
pub(super) fn proposals(tracks: &Path, options: Options, work: &Work) -> Result<Treatment> {
    let mut profiles = Vec::new();
    for role in ROLES {
        profiles.push((role, measured(&role.file(tracks), work)?));
    }
    Ok(collect(|role| {
        let (_, profile) = profiles.iter().find(|(other, _)| *other == role)?;
        (!silent(profile)).then(|| proposal(role, profile, options))
    }))
}

/// What the app proposes for the track of `role` with `profile`.
fn proposal(role: Role, profile: &Profile, options: Options) -> TrackSettings {
    propose(profile, &options.preset.track(role), &options.goal(profile))
}

fn collect(settings: impl Fn(Role) -> Option<TrackSettings>) -> Treatment {
    Treatment {
        vocals: settings(Role::Vocals),
        drums: settings(Role::Drums),
        bass: settings(Role::Bass),
        other: settings(Role::Other),
    }
}
