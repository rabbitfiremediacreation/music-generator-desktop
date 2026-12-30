//! Compressor and equalizer of single tracks, with synthetic signals.
use super::{
    audio::Block,
    balance_tests::{scattered, sweep, STYLES},
    chain::Chain,
    curve::Curve,
    decision::decide,
    goal::Goal,
    memo::measured,
    preview,
    profile::{Meter, Profile},
    proposal::propose,
    render::render,
    tests::{noise, read, separate, tone, write, Studio, RATE},
    track_plan::{Role, ROLES},
    tracks,
    work::Work,
    Amount, Band, Compressor, Equalizer, Options, Preset, Spectral, Style, TrackSettings,
    Transients, Treatment,
};
use crate::{
    error::Error,
    stems::{
        resample::{convert, WaveOutput},
        wave::WaveFormat,
    },
};
use std::{
    f64::consts::TAU,
    path::{Path, PathBuf},
};
use tokio_util::sync::CancellationToken;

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
        transients: Transients::NEUTRAL,
    }
}

/// A treatment that sets only `role`.
pub(super) fn only(role: Role, settings: TrackSettings) -> Treatment {
    let mut treatment = Treatment::default();
    *match role {
        Role::Vocals => &mut treatment.vocals,
        Role::Drums => &mut treatment.drums,
        Role::Bass => &mut treatment.bass,
        Role::Other => &mut treatment.other,
    } = Some(settings);
    treatment
}

pub(super) fn options(treatment: Treatment) -> Options {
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
    treat_in(&Studio::new(), track, role, options(only(role, settings))).0
}

/// Treat `track` in `studio` as the only track of a song and return the result and the tracks.
pub(super) fn treat_in(
    studio: &Studio,
    track: &Block,
    role: Role,
    options: Options,
) -> (Block, PathBuf) {
    write(&studio.source(), WaveFormat::Float32, RATE, 2, track);
    let tracks = separate(studio, role.name(), track);
    let (treated, _) = tracks::treat(
        &studio.source(),
        &measured(&studio.source(), &studio.work).unwrap(),
        &tracks,
        studio.folder.path(),
        options,
        &studio.work,
    )
    .unwrap();
    (read(&treated), tracks)
}

pub(super) fn sines(seconds: f64, parts: &[(f64, f64)]) -> Block {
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

/// Two tones and noise that swell once a second, at the rate of the separation.
fn swelling() -> Block {
    let mut seed = 3;
    sines(3.0, &[(90.0, 0.2), (2_500.0, 0.05)])
        .into_iter()
        .enumerate()
        .map(|(frame, pair)| {
            let swell = 0.5 + 0.5 * (TAU * frame as f64 / f64::from(RATE)).sin();
            pair.map(|sample| swell * (sample + 0.05 * noise(&mut seed)))
        })
        .collect()
}

/// The stages that `decide` chooses for `role`, run over the whole `track` in memory.
fn expected(track: &Block, tracks: &Path, role: Role, options: Options, studio: &Studio) -> Block {
    let song = measured(&studio.source(), &studio.work).unwrap();
    let decisions = decide(tracks, &song, options, &studio.work).unwrap();
    let decision = decisions.iter().find(|item| item.role == role).unwrap();
    let mut chain = Chain::new(decision.stages(options, 0, f64::from(RATE)));
    let mut expected = track.clone();
    expected.extend(vec![[0.0; 2]; chain.latency()]);
    chain.process(&mut expected);
    expected
}

/// Check that `track`, treated alone with `options`, lines up sample by sample with its stages
/// run in memory, and that the stages change it.
pub(super) fn assert_on_the_sample(track: &Block, role: Role, options: Options) {
    let studio = Studio::new();
    let (treated, tracks) = treat_in(&studio, track, role, options);
    let expected = expected(track, &tracks, role, options, &studio);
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
fn treated_tracks_stay_on_the_sample() {
    let mut settings = neutral();
    settings.equalizer.low.gain = 4.0;
    settings.equalizer.mid.gain = -3.0;
    settings.compressor.threshold = 2.0;
    settings.compressor.ratio = 3.0;
    let options = options(only(Role::Other, settings));
    assert_on_the_sample(&swelling(), Role::Other, options);
}

/// A low tone under hiss as loud as the tone, which the de-esser of the vocals lowers.
fn hissing() -> Block {
    let mut seed = 5;
    sines(3.0, &[(220.0, 0.1)])
        .into_iter()
        .map(|pair| pair.map(|sample| sample + 0.2 * noise(&mut seed)))
        .collect()
}

/// Level change of `track` in decibels through the stages that `role` gets with "Strong".
fn strong_change(track: &Block, role: Role, instrumental: bool) -> f64 {
    let studio = Studio::new();
    write(&studio.source(), WaveFormat::Float32, RATE, 2, track);
    let tracks = separate(&studio, role.name(), track);
    let options = Options {
        spectral: Spectral::Strong,
        instrumental,
        ..options(only(role, neutral()))
    };
    let treated = expected(track, &tracks, role, options, &studio);
    let power = |frames: &Block| frames.iter().map(|pair| pair[0] * pair[0]).sum::<f64>();
    10.0 * (power(&treated) / power(track)).log10()
}

#[test]
fn only_sung_vocals_are_deessed() {
    let leakage: Block = hissing()
        .into_iter()
        .map(|pair| pair.map(|sample| 0.2 * sample))
        .collect();
    let sung = strong_change(&leakage, Role::Vocals, false);
    assert!(sung < -1.0, "{sung}");
    for (role, instrumental) in [(Role::Vocals, true), (Role::Drums, false)] {
        let kept = strong_change(&leakage, role, instrumental);
        assert!(
            kept.abs() < 0.3,
            "{role:?}, instrumental {instrumental}: {kept}"
        );
    }
}

#[test]
fn deessed_vocals_stay_on_the_sample() {
    let options = Options {
        spectral: Spectral::Strong,
        ..options(only(Role::Vocals, neutral()))
    };
    assert_on_the_sample(&hissing(), Role::Vocals, options);
}

#[test]
fn treated_tracks_meet_a_song_at_another_rate_up_to_its_last_sample() {
    let track = swelling();
    let mut settings = neutral();
    settings.equalizer.low.gain = Band::GAIN.1;
    settings.equalizer.mid.gain = -3.0;
    settings.equalizer.high.gain = Band::GAIN.1;
    settings.compressor.threshold = Compressor::THRESHOLD.0;
    settings.compressor.ratio = Compressor::RATIO.1;
    let options = Options {
        spectral: Spectral::Strong,
        ..options(only(Role::Other, settings))
    };
    assert!(options.valid());
    let studio = Studio::new();
    let song: Block = (0..144_000)
        .map(|frame| [0.1 * (TAU * 440.0 * f64::from(frame) / 48_000.0).sin(); 2])
        .collect();
    write(&studio.source(), WaveFormat::Float32, 48_000, 2, &song);
    let tracks = separate(&studio, "other", &track);
    let (treated, _) = tracks::treat(
        &studio.source(),
        &measured(&studio.source(), &studio.work).unwrap(),
        &tracks,
        studio.folder.path(),
        options,
        &studio.work,
    )
    .unwrap();
    let treated = read(&treated);
    let expected = expected(&track, &tracks, Role::Other, options, &studio);
    let change: Block = expected
        .iter()
        .zip(&track)
        .map(|(treated, raw)| [0, 1].map(|side| treated[side] - raw[side]))
        .collect();
    let change = resampled(&studio, &change, 48_000);
    assert_eq!(treated.len(), song.len());
    let largest = |shift: usize| {
        (0..song.len() - shift)
            .map(|frame| {
                let added = change.get(frame + shift).map_or(0.0, |pair| pair[0]);
                (treated[frame][0] - song[frame][0] - added).abs()
            })
            .fold(0.0, f64::max)
    };
    let tail = song.len() - 480..song.len();
    assert!(tail.clone().any(|frame| change[frame][0].abs() > 1e-2));
    assert!(largest(0) < 1e-5, "{}", largest(0));
    assert!(largest(1) > 1e-3);
}

/// `frames` at the rate of the separation, converted to `rate` like the master does.
fn resampled(studio: &Studio, frames: &Block, rate: u32) -> Block {
    let [from, to] = ["from.wav", "to.wav"].map(|name| studio.folder.path().join(name));
    write(&from, WaveFormat::Float32, RATE, 2, frames);
    let output = WaveOutput {
        rate,
        channels: 2,
        format: WaveFormat::Float32,
        clip_ceiling: None,
        finish: Chain::default(),
    };
    convert(
        &from,
        &to,
        frames.len() as u64,
        output,
        &CancellationToken::new(),
        |_| {},
    )
    .unwrap();
    read(&to)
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
        spectrum: Curve::through(|_| Some(tone)),
        ..Profile::default()
    }
}

fn gains(settings: TrackSettings) -> [f64; 3] {
    let Equalizer { low, mid, high } = settings.equalizer;
    [low.gain, mid.gain, high.gain]
}

#[test]
fn proposals_stay_within_the_limits() {
    let mut seed = 11;
    let extreme = |tone: f64, preset: Preset, role: Role| {
        let profile = profile(-20.0, 10.0, tone);
        let goal = Goal::new(Style::Pop, Amount(0), &profile.spectrum);
        gains(propose(&profile, &preset.track(role), &goal))
    };
    let limits: Vec<_> = PRESETS
        .into_iter()
        .flat_map(|preset| ROLES.map(|role| (preset, role)))
        .map(|(preset, role)| {
            let (most, least) = (extreme(-60.0, preset, role), extreme(60.0, preset, role));
            (preset, role, most, least)
        })
        .collect();
    for _ in 0..300 {
        let profile = Profile {
            spectrum: scattered(&mut seed),
            ..profile(
                -25.0 + 20.0 * noise(&mut seed),
                15.0 + 15.0 * noise(&mut seed),
                40.0 * noise(&mut seed),
            )
        };
        for (style, amount) in STYLES
            .into_iter()
            .flat_map(|style| sweep().map(move |amount| (style, amount)))
        {
            let goal = Goal::new(style, amount, &profile.spectrum);
            let reach = 3.0 * f64::from(amount.0) / 100.0 + 1e-9;
            for (preset, role, most, least) in &limits {
                let proposal = propose(&profile, &preset.track(*role), &goal);
                assert!(options(only(*role, proposal)).valid(), "{proposal:?}");
                for (band, gain) in gains(proposal).into_iter().enumerate() {
                    assert!(
                        (least[band] - reach..=most[band] + reach).contains(&gain),
                        "{preset:?} {style:?} {amount:?} {role:?} {band}: {gain}"
                    );
                }
            }
        }
    }
}

#[test]
fn bands_the_preset_switches_off_stay_off_with_every_style() {
    let mut seed = 13;
    for _ in 0..100 {
        let profile = Profile {
            spectrum: scattered(&mut seed),
            ..profile(-20.0, 10.0, 0.0)
        };
        for (style, amount) in STYLES
            .into_iter()
            .flat_map(|style| sweep().map(move |amount| (style, amount)))
        {
            let goal = Goal::new(style, amount, &profile.spectrum);
            for preset in PRESETS {
                let bass = propose(&profile, &preset.track(Role::Bass), &goal);
                assert_eq!(gains(bass), [0.0; 3], "{preset:?} {style:?} {amount:?}");
                let [low, ..] = gains(propose(&profile, &preset.track(Role::Vocals), &goal));
                assert_eq!(low, 0.0, "{preset:?} {style:?} {amount:?}");
            }
        }
    }
}

#[test]
fn only_dynamic_tracks_get_a_compressor() {
    let target = Preset::Balanced.track(Role::Vocals);
    let dynamic = propose(&profile(-20.0, 20.0, 0.0), &target, &Goal::Preset).compressor;
    let dense = propose(&profile(-20.0, 6.0, 0.0), &target, &Goal::Preset).compressor;
    assert!(dynamic.ratio > 1.2, "{dynamic:?}");
    assert_eq!(dense.ratio, 1.0);
    let punchy = Preset::Punchy.track(Role::Drums);
    let balanced = Preset::Balanced.track(Role::Drums);
    let drums = profile(-20.0, 13.0, 0.0);
    assert!(
        propose(&drums, &punchy, &Goal::Preset).compressor.ratio
            > propose(&drums, &balanced, &Goal::Preset).compressor.ratio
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
            None,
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

#[test]
fn a_cancelled_preview_stops_and_a_running_one_plays_both_versions() {
    let studio = Studio::new();
    let track = sines(3.0, &[(200.0, 0.2)]);
    write(&studio.source(), WaveFormat::Float32, RATE, 2, &track);
    let tracks = separate(&studio, "drums", &track);
    let options = options(Treatment::default());
    let folder = |name: &str| {
        let folder = studio.folder.path().join(name);
        std::fs::create_dir(&folder).unwrap();
        folder
    };
    let bytes = preview::render(
        &studio.source(),
        Some(&tracks),
        &folder("heard"),
        options,
        None,
        preview::Part::Loudest,
        &studio.work,
    );
    let bytes = bytes.unwrap();
    let audio_end = 12 + track.len() * 16;
    assert_eq!(&bytes[4..8], &u32::MAX.to_le_bytes());
    assert_eq!(&bytes[8..12], &((track.len() * 16) as u32).to_le_bytes());
    assert_eq!(bytes.len(), audio_end + 75 * 8 * 4);
    let peak = |channel: usize| {
        let offset = audio_end + channel * 4;
        f32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
    };
    assert_eq!(peak(0), 0.0);
    assert!((peak(2) - 0.2).abs() < 0.001);
    assert!((peak(3) - 0.2).abs() < 0.001);
    let stereo = preview::render(
        &studio.source(),
        None,
        &folder("stereo"),
        Options {
            tracks: false,
            ..options
        },
        None,
        preview::Part::Loudest,
        &studio.work,
    )
    .unwrap();
    assert_eq!(&stereo[..12], &bytes[..12]);
    assert_eq!(stereo.len(), audio_end);
    let cancel = CancellationToken::new();
    cancel.cancel();
    let stopped = preview::render(
        &studio.source(),
        Some(&tracks),
        &folder("stopped"),
        options,
        None,
        preview::Part::Loudest,
        &Work::new(cancel),
    );
    assert!(matches!(stopped, Err(Error::Cancelled)));
}
