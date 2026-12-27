//! Synthetic signals through the dynamic equalizer and its proposals.
use super::{proposal::propose, DynamicEq, DynamicEqBand, DynamicEqBands};
use crate::{
    mastering::{
        audio::Block,
        chain::Chain,
        render::shaping,
        tests::{music, noise, read, separate, tone, write, Studio, RATE},
        track_plan::Role,
        track_tests::{neutral, only},
        tracks, Amount, Options, Preset, Spectral,
    },
    stems::wave::WaveFormat,
};
use std::f64::consts::TAU;

const LOUDNESS: f64 = -20.0;
const HARSH: DynamicEqBand = DynamicEqBand {
    frequency: 3_000.0,
    q: 1.0,
    threshold: 0.0,
    reduction: 6.0,
};

fn sine(frequency: f64, level: f64, seconds: f64, rate: u32) -> Block {
    (0..(seconds * f64::from(rate)) as usize)
        .map(|frame| {
            let phase = TAU * frequency * frame as f64 / f64::from(rate);
            [10_f64.powf(level / 20.0) * phase.sin(); 2]
        })
        .collect()
}

fn bands(bands: &[DynamicEqBand]) -> DynamicEqBands {
    bands.iter().copied().collect()
}

/// `sound` behind the bands, for a song at `LOUDNESS`.
fn treated(sound: &Block, set: &[DynamicEqBand], rate: u32) -> Block {
    let stage = bands(set).stage(Some(LOUDNESS), f64::from(rate));
    let mut block = sound.clone();
    Chain::new(stage.into_iter().collect()).process(&mut block);
    block
}

/// The change of a steady tone in decibels, once the detector has settled.
fn change(frequency: f64, level: f64, band: DynamicEqBand, rate: u32) -> f64 {
    let sound = sine(frequency, level, 1.0, rate);
    let settled = rate as usize / 2..;
    let after = treated(&sound, &[band], rate)[settled.clone()].to_vec();
    tone(&after, frequency, rate) - tone(&sound[settled].to_vec(), frequency, rate)
}

#[test]
fn a_band_lowers_only_what_rises_above_its_threshold_and_never_more_than_its_limit() {
    for rate in [44_100, 48_000, 96_000] {
        let quiet = sine(HARSH.frequency, LOUDNESS - 0.5, 1.0, rate);
        assert_eq!(treated(&quiet, &[HARSH], rate), quiet, "below: untouched");
        let mut last = 0.0;
        for above in [3.0, 6.0, 12.0, 24.0] {
            let gain = change(HARSH.frequency, LOUDNESS + above, HARSH, rate);
            // The detector follows the peaks of a tone up to about one decibel below them.
            let expected = [above, above - 1.2].map(|above| -(above * 0.65).min(HARSH.reduction));
            assert!(
                (expected[0] - 0.05..expected[1] + 0.05).contains(&gain),
                "{above}: {gain}"
            );
            assert!(gain <= last);
            last = gain;
        }
    }
}

#[test]
fn other_ranges_keep_their_level_while_a_band_works() {
    let loud = sine(HARSH.frequency, LOUDNESS + 12.0, 1.0, RATE);
    let quiet = sine(250.0, LOUDNESS, 1.0, RATE);
    let mixed: Block = (loud.iter().zip(&quiet))
        .map(|(a, b)| [a[0] + b[0], a[1] + b[1]])
        .collect();
    let settled = RATE as usize / 2..;
    let after = treated(&mixed, &[HARSH], RATE)[settled.clone()].to_vec();
    let before = mixed[settled].to_vec();
    let change = |hz| tone(&after, hz, RATE) - tone(&before, hz, RATE);
    assert!(change(3_000.0) < -5.5, "{}", change(3_000.0));
    assert!(change(250.0).abs() < 0.15, "{}", change(250.0));
}

#[test]
fn no_frequency_ever_rises() {
    for reduction in [2.0, 6.0] {
        for q in [DynamicEqBand::Q.0, 1.0, DynamicEqBand::Q.1] {
            for step in 0..28 {
                let frequency = 60.0 * 2_f64.powf(f64::from(step) / 3.5);
                let band = DynamicEqBand {
                    q,
                    reduction,
                    threshold: DynamicEqBand::THRESHOLD.0,
                    ..HARSH
                };
                let gain = change(frequency, LOUDNESS, band, RATE);
                assert!(gain < 0.01, "{frequency} Hz, Q {q}: {gain}");
            }
        }
    }
}

#[test]
fn a_passage_recovers_after_a_loud_note() {
    let mut sound = sine(HARSH.frequency, LOUDNESS + 12.0, 0.5, RATE);
    sound.extend(sine(HARSH.frequency, LOUDNESS - 3.0, 1.0, RATE));
    let after = treated(&sound, &[HARSH], RATE);
    let late = RATE as usize;
    assert_eq!(after[late..], sound[late..]);
}

/// A loud sound on one side only: the other one goes down by the same factor.
#[test]
fn both_channels_share_one_gain() {
    let loud = sine(HARSH.frequency, LOUDNESS + 12.0, 1.0, RATE);
    let sound: Block = loud.iter().map(|[left, _]| [*left, left * 0.1]).collect();
    for [left, right] in treated(&sound, &[HARSH], RATE) {
        assert!((left * 0.1 - right).abs() < 1e-12);
    }
}

/// Notes at the lowest frequency are where a fast detector ripples the most.
#[test]
fn a_steady_low_note_stays_clean() {
    for (frequency, clean) in [(100.0, -36.0), (200.0, -40.0), (1_000.0, -50.0)] {
        let band = DynamicEqBand { frequency, ..HARSH };
        let sound = sine(frequency, LOUDNESS + 6.0, 1.0, 48_000);
        let after = treated(&sound, &[band], 48_000)[24_000..].to_vec();
        let distance = tone(&after, 3.0 * frequency, 48_000) - tone(&after, frequency, 48_000);
        assert!(distance < clean, "{frequency}: {distance}");
    }
}

#[test]
fn only_bands_that_can_change_something_become_a_stage() {
    let none = [
        DynamicEqBand {
            reduction: 0.0,
            ..HARSH
        },
        DynamicEqBand {
            frequency: 12_000.0,
            ..HARSH
        },
    ];
    assert!(bands(&[]).stage(Some(LOUDNESS), 48_000.0).is_none());
    assert!(bands(&none).stage(Some(LOUDNESS), 22_050.0).is_none());
    assert!(bands(&[HARSH]).stage(None, 48_000.0).is_none());
}

#[test]
fn stored_options_without_the_dynamic_equalizer_leave_it_off() {
    let options: Options = serde_json::from_str(r#"{"tracks":true}"#).unwrap();
    assert!(options.dynamic_eq.is_off() && Options::default().dynamic_eq.is_off());
    let written = serde_json::to_string(&options).unwrap();
    assert!(!written.contains("dynamic_eq"), "{written}");
}

#[test]
fn values_beyond_the_limits_and_a_fourth_band_are_refused() {
    let with = |band: DynamicEqBand| Options {
        dynamic_eq: DynamicEq {
            other: bands(&[HARSH, band]),
            ..DynamicEq::OFF
        },
        ..Options::default()
    };
    assert!(with(HARSH).valid());
    for (frequency, q, threshold, reduction) in [
        (99.0, 1.0, 0.0, 3.0),
        (12_001.0, 1.0, 0.0, 3.0),
        (3_000.0, 0.4, 0.0, 3.0),
        (3_000.0, 4.1, 0.0, 3.0),
        (3_000.0, 1.0, -41.0, 3.0),
        (3_000.0, 1.0, 13.0, 3.0),
        (3_000.0, 1.0, 0.0, 6.1),
        (3_000.0, 1.0, 0.0, -1.0),
        (f64::NAN, 1.0, 0.0, 3.0),
    ] {
        assert!(!with(DynamicEqBand {
            frequency,
            q,
            threshold,
            reduction
        })
        .valid());
    }
    let list = |count| serde_json::to_value(vec![HARSH; count]).unwrap();
    assert!(serde_json::from_value::<DynamicEqBands>(list(3)).is_ok());
    assert!(serde_json::from_value::<DynamicEqBands>(list(4)).is_err());
}

/// The song before loudness and limiter.
fn shaped(options: Options, tracks: Option<Role>, sound: &Block) -> Block {
    let studio = Studio::new();
    write(&studio.source(), WaveFormat::Float32, RATE, 2, sound);
    let folder = studio.folder.path();
    let profile = crate::mastering::render::measure(&studio.source(), &studio.work).unwrap();
    let input = match tracks {
        Some(role) => {
            let stems = separate(&studio, role.name(), sound);
            let work = &studio.work;
            tracks::treat(&studio.source(), &profile, &stems, folder, options, work)
                .unwrap()
                .0
        }
        None => studio.source(),
    };
    let stages = shaping(&profile, options, tracks.is_some(), 0, f64::from(RATE));
    let target = folder.join("shaped.wav");
    let written = Some((target.as_path(), WaveFormat::Float32));
    crate::mastering::render::run(&input, stages, written, &studio.work).unwrap();
    read(&target)
}

/// A band on the song reaches the song, a band on a track only this track, whatever else is set.
#[test]
fn bands_reach_the_song_or_exactly_one_track() {
    let sound = burst(3_000.0, 6.0);
    let options = |dynamic_eq| Options {
        preset: Preset::Balanced,
        spectral: Spectral::Off,
        low_end: Amount::OFF,
        treatment: only(Role::Vocals, neutral()),
        dynamic_eq,
        ..Options::default()
    };
    let set = bands(&[DynamicEqBand {
        threshold: -10.0,
        ..HARSH
    }]);
    let song = DynamicEq {
        song: set,
        ..DynamicEq::OFF
    };
    let vocals = DynamicEq {
        vocals: set,
        ..DynamicEq::OFF
    };
    let level =
        |dynamic_eq, tracks| tone(&shaped(options(dynamic_eq), tracks, &sound), 3_000.0, RATE);
    let off = level(DynamicEq::OFF, None);
    assert!(level(song, None) < off - 2.0);
    assert!((level(vocals, None) - off).abs() < 1e-9, "stereo: ignored");
    let off = level(DynamicEq::OFF, Some(Role::Vocals));
    assert!(level(vocals, Some(Role::Vocals)) < off - 2.0);
    assert!(level(song, Some(Role::Vocals)) < off - 2.0);
    let drums = DynamicEq {
        drums: set,
        ..DynamicEq::OFF
    };
    assert!((level(drums, Some(Role::Vocals)) - off).abs() < 1e-9);
}

/// A steady chord and hiss. For half a second in every four, one tone sticks out.
fn burst(frequency: f64, seconds: f64) -> Block {
    let mut seed = 5;
    (0..(seconds * f64::from(RATE)) as usize)
        .map(|frame| {
            let time = frame as f64 / f64::from(RATE);
            let sine = |hz: f64| (TAU * hz * time).sin();
            let loud = if time % 4.0 > 3.5 { 0.3 } else { 0.01 };
            let chord = 0.1 * (sine(220.0) + sine(330.0) + sine(660.0));
            [chord + loud * sine(frequency) + 0.02 * noise(&mut seed); 2]
        })
        .collect()
}

fn proposed(sound: &Block) -> Vec<DynamicEqBand> {
    let studio = Studio::new();
    write(&studio.source(), WaveFormat::Float32, RATE, 2, sound);
    propose(&studio.source(), &studio.work).unwrap().into()
}

#[test]
fn a_tone_that_sticks_out_now_and_then_gets_a_band_that_spares_the_rest() {
    let sound = burst(3_000.0, 16.0);
    let [band] = proposed(&sound)[..] else {
        panic!("one band");
    };
    assert!((2_500.0..=3_150.0).contains(&band.frequency), "{band:?}");
    assert!(band.reduction >= 3.0, "{band:?}");
    let options = Options {
        spectral: Spectral::Off,
        low_end: Amount::OFF,
        ..Options::default()
    };
    let on = Options {
        dynamic_eq: DynamicEq {
            song: bands(&[band]),
            ..DynamicEq::OFF
        },
        ..options
    };
    let [before, after] = [options, on].map(|options| shaped(options, None, &sound));
    let change = |from: f64, to: f64| {
        let part = (from * f64::from(RATE)) as usize..(to * f64::from(RATE)) as usize;
        let level = |song: &Block| tone(&song[part.clone()].to_vec(), 3_000.0, RATE);
        level(&after) - level(&before)
    };
    assert!(change(7.7, 7.95) < -2.0, "{}", change(7.7, 7.95));
    assert!(change(5.0, 7.0).abs() < 0.05, "{}", change(5.0, 7.0));
}

#[test]
fn steady_music_and_a_chorus_that_raises_everything_propose_nothing() {
    let steady = music(16.0, RATE, 0.3, 0.3);
    let chorus = (steady.iter().enumerate())
        .map(|(frame, pair)| {
            let loud = frame > steady.len() / 2;
            pair.map(|sample| if loud { sample * 2.0 } else { sample })
        })
        .collect();
    let silence = vec![[0.0; 2]; 16 * RATE as usize];
    for sound in [&steady, &chorus, &silence, &burst(3_000.0, 3.0)] {
        assert_eq!(proposed(sound), []);
    }
}

#[test]
fn booming_and_harsh_ranges_are_proposed_but_sibilants_and_the_low_end_are_not() {
    let near = |frequency: f64| {
        let found = proposed(&burst(frequency, 16.0));
        found
            .iter()
            .any(|band| (band.frequency / frequency).log2().abs() < 0.4)
    };
    for (frequency, expected) in [
        (180.0, true),
        (3_500.0, true),
        (50.0, false),
        (8_000.0, false),
    ] {
        assert_eq!(near(frequency), expected, "{frequency}");
    }
}
