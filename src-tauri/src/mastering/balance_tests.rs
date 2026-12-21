//! The tonal balance of the whole song against the target curve of its style, measured the way
//! the app measures songs.
use super::{
    curve::{Curve, BANDS, BODY},
    goal::Goal,
    plan::balance,
    profile::{Meter, Profile},
    proposal::Measure,
    tests::{noise, RATE},
    Amount, Preset, Style,
};
use std::f64::consts::TAU;

const PRESETS: [Preset; 4] = [
    Preset::Balanced,
    Preset::Punchy,
    Preset::Warm,
    Preset::Clear,
];
pub(super) const STYLES: [Style; 6] = [
    Style::Neutral,
    Style::Pop,
    Style::Electronic,
    Style::Rock,
    Style::HipHop,
    Style::Acoustic,
];
pub(super) const AMOUNTS: [Amount; 3] = [Amount(0), Amount(50), Amount(100)];

/// Every strength the dialog offers, in steps of 1 %.
pub(super) fn sweep() -> impl Iterator<Item = Amount> {
    (0..=100).map(Amount)
}

/// A spectrum with a random level between -20 and 20 dB in every band.
pub(super) fn scattered(seed: &mut u32) -> Curve {
    let levels: Vec<f64> = (0..BANDS).map(|_| 20.0 * noise(seed)).collect();
    Curve::through(|frequency| {
        let band = (3.0 * (frequency / 1_000.0).log2()).round() as i32 + 15;
        Some(levels[band as usize])
    })
}

/// What `style` with `amount` gives a song with `profile`.
fn gains(profile: &Profile, preset: Preset, style: Style, amount: Amount) -> [f64; 4] {
    balance(
        profile,
        preset,
        &Goal::new(style, amount, &profile.spectrum),
    )
}

/// `samples` at `rate` in both channels, measured as a master measures a song.
fn measured(rate: u32, samples: &[f64]) -> Profile {
    let frames: Vec<[f64; 2]> = samples.iter().map(|&sample| [sample, sample]).collect();
    let mut meter = Meter::new(f64::from(rate), 2);
    meter.add(&frames);
    meter.finish()
}

/// Ten seconds of white noise.
fn white(rate: u32) -> Profile {
    let mut seed = 7;
    let samples: Vec<f64> = (0..rate * 10).map(|_| 0.1 * noise(&mut seed)).collect();
    measured(rate, &samples)
}

/// Two seconds of many sines with random phases whose power per octave follows `curve`, and its
/// lowest band continues a third of an octave further down, as the sub-bass of a song does.
fn shaped(curve: &Curve, rate: u32) -> Profile {
    const PER_BAND: usize = 24;
    let mut seed = 5;
    let mut samples = vec![0.0; rate as usize * 2];
    let (lowest, level) = curve.bands().next().unwrap();
    let below = (lowest / 2f64.powf(1.0 / 3.0), level);
    for (center, level) in std::iter::once(below).chain(curve.bands()) {
        let amplitude = 0.01 * (2.0 * 10f64.powf(level.unwrap() / 10.0) / PER_BAND as f64).sqrt();
        for step in 0..PER_BAND {
            let offset = ((step as f64 + 0.5) / PER_BAND as f64 - 0.5) / 3.0;
            let frequency = center * 2f64.powf(offset);
            let turn = TAU * frequency / f64::from(rate);
            let mut phase = TAU * noise(&mut seed);
            for sample in &mut samples {
                *sample += amplitude * phase.sin();
                phase += turn;
            }
        }
    }
    measured(rate, &samples)
}

/// A song whose smoothed spectrum lies at `level` in every band.
fn flat(level: impl Fn(f64) -> f64) -> Profile {
    Profile {
        loudness: Some(-14.0),
        spectrum: Curve::through(|frequency| Some(level(frequency))),
        ..Profile::default()
    }
}

/// A song exactly on the curve of `style`.
fn on_curve(style: Style) -> Profile {
    let curve = style.curve();
    flat(|frequency| curve.level((frequency, frequency)).unwrap())
}

#[test]
fn white_noise_rises_by_three_decibels_per_octave() {
    let spectrum = white(RATE).spectrum;
    assert!(spectrum.level(BODY).unwrap().abs() < 0.5);
    let level = |frequency: f64| spectrum.level((frequency, frequency)).unwrap();
    for (low, high) in [
        (62.5, 125.0),
        (250.0, 500.0),
        (1_000.0, 2_000.0),
        (4_000.0, 8_000.0),
    ] {
        let octave = level(high) - level(low);
        assert!((octave - 3.0).abs() < 1.0, "{low} Hz: {octave}");
    }
    assert!(spectrum.bands().all(|(_, level)| level.is_some()));
}

#[test]
fn a_measured_curve_as_its_own_target_changes_nothing() {
    for rate in [44_100, 48_000] {
        let profile = white(rate);
        for amount in AMOUNTS {
            let goal = Goal::curve(&profile.spectrum, amount, &profile.spectrum);
            let gains = balance(&profile, Preset::Balanced, &goal);
            assert_eq!(gains, [0.0; 4], "{rate} {amount:?}");
        }
    }
}

#[test]
fn a_song_on_the_curve_of_its_style_stays_unchanged() {
    for style in STYLES.into_iter().skip(1) {
        let gains = AMOUNTS.map(|amount| gains(&on_curve(style), Preset::Balanced, style, amount));
        assert_eq!(gains, [[0.0; 4]; 3], "{style:?}");
    }
}

#[test]
fn a_measured_song_on_the_curve_of_its_style_gets_nothing_audible() {
    // The measurement reads within 0.2 dB, and air keeps a rest that small next to presence.
    for rate in [44_100, 48_000] {
        for style in STYLES.into_iter().skip(1) {
            let profile = shaped(&style.curve(), rate);
            for amount in AMOUNTS {
                let gains = gains(&profile, Preset::Balanced, style, amount);
                assert_eq!(gains[..3], [0.0; 3], "{rate} {style:?} {amount:?}");
                assert!(
                    gains[3].abs() < 0.1,
                    "{rate} {style:?} {amount:?} {gains:?}"
                );
            }
        }
    }
}

#[test]
fn the_amount_never_changes_a_song_on_its_curve() {
    for style in STYLES {
        let profile = on_curve(style);
        for preset in PRESETS {
            let gains = AMOUNTS.map(|amount| gains(&profile, preset, style, amount));
            assert!(
                gains.iter().all(|other| *other == gains[0]),
                "{style:?} {preset:?}"
            );
        }
    }
}

#[test]
fn the_neutral_style_measures_and_corrects_as_before() {
    let mut seed = 3;
    for _ in 0..200 {
        let profile = Profile {
            bass: 20.0 * noise(&mut seed),
            warmth: 20.0 * noise(&mut seed),
            presence: 20.0 * noise(&mut seed),
            air: 20.0 * noise(&mut seed),
            ..flat(|frequency| frequency.log2())
        };
        for preset in PRESETS {
            let target = preset.target();
            let presence = target.presence.gain(profile.presence);
            let before = [
                target.bass.gain(profile.bass),
                target.warmth.gain(profile.warmth),
                presence,
                target.air.gain(profile.air + presence),
            ];
            for amount in AMOUNTS {
                assert_eq!(gains(&profile, preset, Style::Neutral, amount), before);
            }
        }
    }
}

#[test]
fn styles_stay_within_the_limits_of_the_preset_and_their_reach() {
    let mut seed = 3;
    for preset in PRESETS {
        let most = gains(&flat(|_| -60.0), preset, Style::Pop, Amount(0));
        let least = gains(&flat(|_| 60.0), preset, Style::Pop, Amount(0));
        for _ in 0..100 {
            let profile = Profile {
                spectrum: scattered(&mut seed),
                ..flat(|_| 0.0)
            };
            for (style, amount) in STYLES
                .into_iter()
                .flat_map(|style| sweep().map(move |amount| (style, amount)))
            {
                let reach = 3.0 * amount.share() + 1e-9;
                let gains = gains(&profile, preset, style, amount);
                for band in 0..4 {
                    assert!(
                        (least[band] - reach..=most[band] + reach).contains(&gains[band]),
                        "{preset:?} {style:?} {amount:?} {gains:?}"
                    );
                }
            }
        }
    }
}

/// What `style` gives `profile` at every strength, each band counted in the direction its style
/// moves it, so it may only grow. Presence reaches into the air, so the highs also count as
/// presence and air together where the style moves both the same way.
fn moves(profile: &Profile, preset: Preset, style: Style) -> Vec<[f64; 4]> {
    let goal = Goal::new(style, Amount(100), &profile.spectrum);
    let direction = |measure: Measure| goal.shift(measure).signum();
    let highs =
        (direction(Measure::Presence) == direction(Measure::Air)).then(|| direction(Measure::Air));
    sweep()
        .map(|amount| {
            let [bass, warmth, presence, air] = gains(profile, preset, style, amount);
            [
                bass * direction(Measure::Bass),
                warmth * direction(Measure::Warmth),
                presence * direction(Measure::Presence),
                highs.map_or(0.0, |highs| (presence + air) * highs),
            ]
        })
        .collect()
}

/// That no band of `profile` ever moves less under a stronger style.
fn assert_onwards(profile: &Profile, preset: Preset, style: Style) {
    let moves = moves(profile, preset, style);
    for (weaker, stronger) in moves.iter().zip(&moves[1..]) {
        for band in 0..4 {
            assert!(
                stronger[band] >= weaker[band] - 1e-9,
                "{preset:?} {style:?} {band}: {weaker:?} {stronger:?}"
            );
        }
    }
}

/// A song at 0 dB everywhere but `presence` and `air` in those measures.
fn highs(presence: f64, air: f64) -> Profile {
    flat(|frequency| match frequency {
        3_500.0..8_500.0 => presence,
        9_000.0.. => air,
        _ => 0.0,
    })
}

#[test]
fn a_stronger_style_never_moves_a_band_less() {
    let mut seed = 9;
    for _ in 0..100 {
        let profile = Profile {
            spectrum: scattered(&mut seed),
            ..flat(|_| 0.0)
        };
        for preset in PRESETS {
            for style in STYLES {
                assert_onwards(&profile, preset, style);
            }
        }
    }
}

#[test]
fn the_highs_never_turn_back_where_presence_starts_to_count() {
    // Presence is corrected from about 0.3 dB on, which once let the air turn the other way.
    let song = highs(-1.3, -9.0);
    let both = |amount| {
        let [_, _, presence, air] = gains(&song, Preset::Balanced, Style::HipHop, Amount(amount));
        presence + air
    };
    assert!(
        both(10) <= both(0) + 1e-9 && both(20) <= both(10) + 1e-9,
        "{} {}",
        both(0),
        both(10)
    );
    for presence in (-60..=10).map(|tenths| f64::from(tenths) / 10.0) {
        for air in [-12.0, -9.0, -6.0, -3.0] {
            for preset in PRESETS {
                for style in STYLES {
                    assert_onwards(&highs(presence, air), preset, style);
                }
            }
        }
    }
}

#[test]
fn the_amount_lets_a_style_reach_beyond_the_preset() {
    // A song on the neutral curve, mastered as hip-hop with "Balanced", which on its own never
    // touches the bass and never lowers presence or air.
    let song = on_curve(Style::Neutral);
    let [bass, _, presence, air] = gains(&song, Preset::Balanced, Style::HipHop, Amount(0));
    assert_eq!([bass, presence, air], [0.0; 3]);
    let [half, ..] = gains(&song, Preset::Balanced, Style::HipHop, Amount(50));
    let [full, _, presence, _] = gains(&song, Preset::Balanced, Style::HipHop, Amount(100));
    assert!((half - 1.5).abs() < 1e-9, "{half}");
    assert!(full > 2.5 && full <= 3.0, "{full}");
    assert!(presence < -0.5, "{presence}");
}

#[test]
fn styles_change_what_a_song_gets() {
    let song = flat(|frequency| if frequency < 150.0 { 10.0 } else { -4.0 });
    let presence = |style| gains(&song, Preset::Clear, style, Amount(0))[2];
    assert!(presence(Style::Pop) > presence(Style::HipHop));
    let bass = |style| gains(&song, Preset::Punchy, style, Amount(0))[0];
    assert!(bass(Style::HipHop) > bass(Style::Acoustic));
}

#[test]
fn styles_follow_only_what_the_sample_rate_holds() {
    let band = |curve: Curve| curve.level((10_000.0, 10_100.0)).unwrap();
    let partial = Goal::new(Style::Pop, Amount::default(), &white(22_050).spectrum);
    let expected = band(Style::Pop.curve()) - band(Style::Neutral.curve());
    assert!((partial.shift(Measure::Air) - expected).abs() < 1e-9);
    let spectrum = white(16_000).spectrum;
    assert_eq!(spectrum.level(Measure::Air.range()), None);
    let none = Goal::new(Style::Pop, Amount::default(), &spectrum);
    assert_eq!(none.shift(Measure::Air), 0.0);
    assert!(none.shift(Measure::Presence) > 0.0);
}
