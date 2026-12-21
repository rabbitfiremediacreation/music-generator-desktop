//! Compressor and equalizer of single tracks, with synthetic signals.
use super::{
    audio::Block,
    chain::Chain,
    decision::decide,
    profile::{Meter, Profile},
    proposal::propose,
    render::render,
    tests::{noise, read, separate, tone, write, Studio, RATE},
    track_plan::{Role, ROLES},
    tracks, Band, Compressor, Equalizer, Options, Preset, Spectral, TrackSettings, Treatment,
};
use crate::stems::wave::WaveFormat;
use std::f64::consts::TAU;

const PRESETS: [Preset; 4] = [
    Preset::Balanced,
    Preset::Punchy,
    Preset::Warm,
    Preset::Clear,
];

/// Settings that leave a track as it is.
pub(super) fn neutral() -> TrackSettings {
    TrackSettings {
        compressor: Compressor {
            threshold: 10.0,
            ratio: 1.0,
            attack_ms: 10.0,
            release_ms: 100.0,
        },
        equalizer: Equalizer {
            low: Band {
                frequency: 100.0,
                gain: 0.0,
            },
            mid: Band {
                frequency: 1_000.0,
                gain: 0.0,
            },
            high: Band {
                frequency: 5_000.0,
                gain: 0.0,
            },
        },
    }
}

fn only(role: Role, settings: TrackSettings) -> Treatment {
    let mut treatment = Treatment::default();
    *match role {
        Role::Vocals => &mut treatment.vocals,
        Role::Drums => &mut treatment.drums,
        Role::Bass => &mut treatment.bass,
        Role::Other => &mut treatment.other,
    } = Some(settings);
    treatment
}

fn options(treatment: Treatment) -> Options {
    Options {
        spectral: Spectral::Off,
        tracks: true,
        treatment,
        ..Options::default()
    }
}

/// A song that consists of one track only, treated with `settings`. Without other tracks the
/// result is the treated track itself.
fn treat_alone(track: &Block, role: Role, settings: TrackSettings) -> Block {
    let studio = Studio::new();
    write(&studio.source(), WaveFormat::Float32, RATE, 2, track);
    let tracks = separate(&studio, role.name(), track);
    let options = options(only(role, settings));
    let (treated, _) = tracks::treat(
        &studio.source(),
        &tracks,
        studio.folder.path(),
        options,
        &studio.work,
    )
    .unwrap();
    read(&treated)
}

fn sines(seconds: f64, parts: &[(f64, f64)]) -> Block {
    (0..(seconds * f64::from(RATE)) as usize)
        .map(|frame| {
            let time = frame as f64 / f64::from(RATE);
            let sample = parts
                .iter()
                .map(|(frequency, level)| level * (TAU * frequency * time).sin())
                .sum();
            [sample; 2]
        })
        .collect()
}

fn loudness(frames: &Block) -> f64 {
    let mut meter = Meter::new(f64::from(RATE), 2);
    meter.add(frames);
    meter.finish().loudness.unwrap()
}

#[test]
fn the_equalizer_of_a_track_changes_only_its_bands() {
    let track = sines(3.0, &[(60.0, 0.1), (1_000.0, 0.1), (10_000.0, 0.1)]);
    let mut settings = neutral();
    settings.equalizer.low.gain = 6.0;
    settings.equalizer.high = Band {
        frequency: 4_000.0,
        gain: -6.0,
    };
    let treated = treat_alone(&track, Role::Drums, settings);
    let change = |frequency| tone(&treated, frequency, RATE) - tone(&track, frequency, RATE);
    assert!(change(60.0) > 5.0, "{}", change(60.0));
    assert!(change(1_000.0).abs() < 0.5, "{}", change(1_000.0));
    assert!(change(10_000.0) < -5.0, "{}", change(10_000.0));
}

#[test]
fn a_compressor_evens_out_a_track_and_keeps_its_loudness() {
    let quiet_and_loud: Block = sines(6.0, &[(440.0, 1.0)])
        .into_iter()
        .enumerate()
        .map(|(frame, pair)| {
            let loud = (frame / (RATE as usize / 2)) % 4 == 3;
            pair.map(|sample| sample * if loud { 0.4 } else { 0.1 })
        })
        .collect();
    let mut settings = neutral();
    settings.compressor = Compressor {
        threshold: 0.0,
        ratio: 4.0,
        attack_ms: 5.0,
        release_ms: 50.0,
    };
    let treated = treat_alone(&quiet_and_loud, Role::Vocals, settings);
    let level = |frames: &Block, half: usize| {
        let range = half * RATE as usize / 2 + 4_410..(half + 1) * RATE as usize / 2;
        let power = frames[range.clone()]
            .iter()
            .map(|pair| pair[0] * pair[0])
            .sum::<f64>();
        10.0 * (power / range.len() as f64).log10()
    };
    let spread = |frames: &Block| level(frames, 11) - level(frames, 10);
    let evened = spread(&quiet_and_loud) - spread(&treated);
    assert!(evened > 2.5, "{evened}");
    let kept = loudness(&treated) - loudness(&quiet_and_loud);
    assert!(kept.abs() < 0.5, "{kept}");
}

#[test]
fn treated_tracks_stay_on_the_sample() {
    let mut seed = 3;
    let track: Block = sines(3.0, &[(90.0, 0.2), (2_500.0, 0.05)])
        .into_iter()
        .enumerate()
        .map(|(frame, pair)| {
            let swell = 0.5 + 0.5 * (TAU * frame as f64 / f64::from(RATE)).sin();
            pair.map(|sample| swell * (sample + 0.05 * noise(&mut seed)))
        })
        .collect();
    let mut settings = neutral();
    settings.equalizer.low.gain = 4.0;
    settings.equalizer.mid.gain = -3.0;
    settings.compressor.threshold = 2.0;
    settings.compressor.ratio = 3.0;
    let treated = treat_alone(&track, Role::Other, settings);
    let studio = Studio::new();
    let tracks = separate(&studio, "other", &track);
    let decisions = decide(&tracks, options(only(Role::Other, settings)), &studio.work).unwrap();
    let other = decisions
        .iter()
        .find(|item| item.role == Role::Other)
        .unwrap();
    let mut expected = track.clone();
    Chain::new(other.stages(Spectral::Off, f64::from(RATE))).process(&mut expected);
    assert_eq!(treated.len(), track.len());
    let largest = |shift: usize| {
        (0..track.len() - shift)
            .map(|frame| (treated[frame + shift][0] - expected[frame][0]).abs())
            .fold(0.0, f64::max)
    };
    assert!(largest(0) < 1e-6, "{}", largest(0));
    assert!(largest(1) > 1e-3);
}

#[test]
fn settings_beyond_the_limits_are_refused() {
    let refused = |change: fn(&mut TrackSettings)| {
        let mut settings = neutral();
        change(&mut settings);
        !options(only(Role::Vocals, settings)).valid()
    };
    assert!(options(only(Role::Vocals, neutral())).valid());
    assert!(refused(|settings| settings.compressor.ratio = 8.0));
    assert!(refused(|settings| settings.compressor.threshold = -6.0));
    assert!(refused(|settings| settings.equalizer.high.gain = 4.0));
    assert!(refused(|settings| settings.equalizer.mid.gain = -9.0));
    assert!(refused(
        |settings| settings.equalizer.low.frequency = 2_000.0
    ));
    assert!(refused(|settings| settings.compressor.attack_ms = 0.0));
}

fn profile(loudness: f64, crest: f64, tone: f64) -> Profile {
    Profile {
        loudness: Some(loudness),
        true_peak: loudness + crest + 2.0,
        usual_peak: loudness + crest,
        bass: tone,
        warmth: tone,
        presence: tone,
        air: tone,
        ..Profile::default()
    }
}

#[test]
fn proposals_stay_within_the_limits() {
    let mut seed = 11;
    for _ in 0..2_000 {
        let profile = profile(
            -25.0 + 20.0 * noise(&mut seed),
            15.0 + 15.0 * noise(&mut seed),
            40.0 * noise(&mut seed),
        );
        for preset in PRESETS {
            for role in ROLES {
                let proposal = propose(&profile, &preset.track(role));
                assert!(options(only(role, proposal)).valid(), "{proposal:?}");
            }
        }
    }
}

#[test]
fn only_dynamic_tracks_get_a_compressor() {
    let target = Preset::Balanced.track(Role::Vocals);
    let dynamic = propose(&profile(-20.0, 20.0, 0.0), &target).compressor;
    let dense = propose(&profile(-20.0, 6.0, 0.0), &target).compressor;
    assert!(dynamic.ratio > 1.2, "{dynamic:?}");
    assert_eq!(dense.ratio, 1.0);
    let punchy = Preset::Punchy.track(Role::Drums);
    let balanced = Preset::Balanced.track(Role::Drums);
    let drums = profile(-20.0, 13.0, 0.0);
    assert!(
        propose(&drums, &punchy).compressor.ratio > propose(&drums, &balanced).compressor.ratio
    );
}

#[test]
fn the_master_reports_what_each_track_got() {
    let studio = Studio::new();
    let track = sines(3.0, &[(200.0, 0.2), (3_000.0, 0.05)]);
    write(
        &studio.source(),
        WaveFormat::Float32,
        48_000,
        2,
        &sines(3.0, &[(200.0, 0.2)]),
    );
    let tracks = separate(&studio, "drums", &track);
    let mut chosen = neutral();
    chosen.equalizer.mid.gain = -2.0;
    let target = studio.folder.path().join("master.wav");
    let run = |treatment| {
        let options = options(treatment);
        render(
            &studio.source(),
            Some(&tracks),
            studio.folder.path(),
            &target,
            options,
            &studio.work,
        )
        .unwrap()
        .outcome(options, super::Way::Tracks)
        .treatment
        .unwrap()
    };
    let proposed = run(Treatment::default());
    assert!(proposed.drums.is_some());
    assert_eq!(proposed.vocals, None);
    let manual = run(only(Role::Drums, chosen));
    assert_eq!(manual.drums, Some(chosen));
}
