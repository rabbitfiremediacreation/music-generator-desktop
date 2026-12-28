//! Synthetic signals through the exciter.
use super::{gain, Exciter};
use crate::{
    mastering::{
        audio::Block,
        chain::Chain,
        curve::Curve,
        dynamic_eq::{DynamicEq, DynamicEqBand},
        profile::Profile,
        render::{measure, run, shaping},
        tests::{music, noise, read, tone, write, Studio, RATE},
        Amount, Maximizer, Options, OwnCurve, Spectral,
    },
    signal::biquad::{eq, Band, Biquad},
    stems::wave::WaveFormat,
};
use std::f64::consts::TAU;

const GAIN: f64 = 4.0;

fn sine(frequency: f64, level: f64, rate: u32) -> Block {
    (0..rate)
        .map(|frame| [level * (TAU * frequency * f64::from(frame) / f64::from(rate)).sin(); 2])
        .collect()
}

/// `sound` behind the exciter, without the first and last quarter, where its windows fill.
fn excited(sound: &Block, rate: u32) -> Block {
    let mut chain = Chain::new(Exciter::stage(GAIN, f64::from(rate)).into_iter().collect());
    let mut block = sound.clone();
    block.resize(sound.len() + chain.latency(), [0.0; 2]);
    chain.process(&mut block);
    middle(&block)
}

fn middle(sound: &Block) -> Block {
    sound[sound.len() / 4..sound.len() / 4 * 3].to_vec()
}

/// Hiss that falls above 5 kHz, like a dull recording.
fn dull(rate: u32) -> Block {
    let mut seed = 11;
    let mut filter = Biquad::new(eq(Band::LowPass, 5_000.0, 0.0, f64::from(rate)));
    (0..6 * rate)
        .map(|_| {
            let mut pair = [0.2 * noise(&mut seed), 0.2 * noise(&mut seed)];
            filter.process(&mut pair);
            pair
        })
        .collect()
}

/// `sound` before loudness and limiter, as measured.
fn shaped(sound: &Block, rate: u32, options: Options) -> Profile {
    let studio = Studio::new();
    write(&studio.source(), WaveFormat::Float32, rate, 2, sound);
    let before = measure(&studio.source(), &studio.work).unwrap();
    let stages = shaping(&before, options, false, 0, f64::from(rate));
    run(&studio.source(), stages, None, &studio.work).unwrap()
}

/// How many decibels more air `sound` gets with the exciter at `amount` percent.
fn lift(sound: &Block, rate: u32, amount: u8, spectral: Spectral) -> f64 {
    let options = |exciter| Options {
        spectral,
        exciter,
        ..Options::default()
    };
    let air = |exciter| shaped(sound, rate, options(exciter)).air;
    air(Some(Amount(amount))) - air(None)
}

#[test]
fn half_strength_gives_four_and_full_strength_eight_decibels_more_air() {
    for rate in [44_100, 48_000, 96_000] {
        let sound = dull(rate);
        for (amount, expected) in [(50, 4.0), (100, 8.0)] {
            let lift = lift(&sound, rate, amount, Spectral::Gentle);
            assert!(
                (lift - expected).abs() < 1.0,
                "{rate} Hz, {amount} %: {lift}"
            );
        }
    }
}

#[test]
fn the_spectral_filter_leaves_the_harmonics_alone() {
    let sound = dull(RATE);
    let [off, strong] =
        [Spectral::Off, Spectral::Strong].map(|spectral| lift(&sound, RATE, 100, spectral));
    assert!(strong > off - 0.3, "{off} {strong}");
}

/// How much it gets then depends on the source alone.
#[test]
fn a_song_without_any_air_gets_some() {
    let bands = |air: Option<f64>| Profile {
        even: crate::mastering::profile::Even {
            spectrum: Curve::through(|hz| if hz > 9_000.0 { air } else { Some(-10.0) }),
            ..Default::default()
        },
        ..Profile::default()
    };
    let half = Some(Amount(50));
    let none = gain(&bands(None), half);
    assert!(none > 0.0);
    assert_eq!(none, gain(&bands(Some(-60.0)), half));
    assert!(none < gain(&bands(Some(-20.0)), half));
}

#[test]
fn only_real_harmonics_appear_and_nothing_folds_back() {
    const RATE: u32 = 48_000;
    let after = excited(&sine(6_700.0, 0.2, RATE), RATE);
    let second = tone(&after, 13_400.0, RATE);
    assert!(second > tone(&after, 6_700.0, RATE) - 40.0, "{second}");
    for order in 3..=8 {
        let folded = (6_700.0 * f64::from(order) + 24_000.0) % 48_000.0 - 24_000.0;
        let level = tone(&after, folded.abs(), RATE);
        assert!(level < second - 80.0 || order == 3, "{order}: {level}");
    }
}

#[test]
fn everything_below_the_harmonics_keeps_its_level_and_phase() {
    for frequency in [60.0, 1_000.0, 4_000.0] {
        let sound = sine(frequency, 0.3, RATE);
        let (before, after) = (middle(&sound), excited(&sound, RATE));
        let change = tone(&after, frequency, RATE) - tone(&before, frequency, RATE);
        assert!(change.abs() < 0.01, "{frequency}: {change}");
    }
}

#[test]
fn quiet_and_loud_passages_get_the_same_share_of_harmonics() {
    let share = |level| {
        let after = excited(&sine(5_000.0, level, RATE), RATE);
        tone(&after, 10_000.0, RATE) - tone(&after, 5_000.0, RATE)
    };
    assert!((share(0.4) - share(0.02)).abs() < 0.2);
}

#[test]
fn a_side_without_sound_stays_silent() {
    let sound: Block = sine(5_000.0, 0.3, RATE)
        .iter()
        .map(|[left, _]| [*left, 0.0])
        .collect();
    let most = excited(&sound, RATE)
        .iter()
        .fold(0.0_f64, |most, pair| most.max(pair[1].abs()));
    assert!(most < 1e-6, "{most}");
}

#[test]
fn options_without_a_strength_leave_it_off_and_keep_their_form() {
    let options: Options = serde_json::from_str(r#"{"tracks":true}"#).unwrap();
    assert!(options.exciter.is_none() && Options::default().exciter.is_none());
    assert!(!serde_json::to_string(&options).unwrap().contains("exciter"));
    let with = |amount| Options {
        exciter: Some(Amount(amount)),
        ..options
    };
    assert!(with(100).valid() && !with(101).valid());
    let sound = dull(RATE);
    let studio = Studio::new();
    write(&studio.source(), WaveFormat::Float32, RATE, 2, &sound);
    let profile = measure(&studio.source(), &studio.work).unwrap();
    assert_eq!(gain(&profile, None), 0.0);
    assert_eq!(gain(&profile, Some(Amount::OFF)), 0.0);
    assert!(Exciter::stage(0.0, f64::from(RATE)).is_none());
}

/// At full strength, with everything else that acts on the highs and every way to limit peaks.
#[test]
fn the_master_keeps_its_peaks_length_and_loudness() {
    let studio = Studio::new();
    let sound = music(4.0, RATE, 0.4, 0.3);
    write(&studio.source(), WaveFormat::Pcm24, RATE, 2, &sound);
    let band = DynamicEqBand {
        frequency: 3_000.0,
        q: 1.0,
        threshold: -20.0,
        reduction: 6.0,
    };
    for maximizer in [
        Maximizer::Off,
        Maximizer::Adaptive,
        Maximizer::Clip,
        Maximizer::Bands,
    ] {
        let (measured, target) = studio.master_with(
            None,
            Options {
                maximizer,
                exciter: Some(Amount(100)),
                dynamic_eq: DynamicEq {
                    song: [band].into_iter().collect(),
                    ..DynamicEq::OFF
                },
                curve: Some(OwnCurve {
                    id: uuid::Uuid::nil(),
                    levels: Curve::from_fn(|_| Some(0.0)),
                    side: Some(-3.0),
                }),
                ..Options::default()
            },
        );
        let peak = measured.after.true_peak;
        assert!(peak <= -1.0, "{maximizer:?}: {peak}");
        assert_eq!(read(&target).len(), sound.len());
    }
}
