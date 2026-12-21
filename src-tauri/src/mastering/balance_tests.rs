//! The tonal balance of the whole song against the target curve of its style.
use super::{
    curve::BODY,
    plan::balance,
    profile::{Meter, Profile},
    proposal::Measure,
    tests::{noise, RATE},
    Options, Preset, Style,
};

const PRESETS: [Preset; 4] = [
    Preset::Balanced,
    Preset::Punchy,
    Preset::Warm,
    Preset::Clear,
];
const STYLES: [Style; 6] = [
    Style::Neutral,
    Style::Pop,
    Style::Electronic,
    Style::Rock,
    Style::HipHop,
    Style::Acoustic,
];

fn options(preset: Preset, style: Style) -> Options {
    Options {
        preset,
        style: Some(style),
        ..Options::default()
    }
}

fn tone(levels: [f64; 4]) -> Profile {
    let [bass, warmth, presence, air] = levels;
    Profile {
        loudness: Some(-14.0),
        bass,
        warmth,
        presence,
        air,
        ..Profile::default()
    }
}

#[test]
fn white_noise_rises_by_three_decibels_per_octave() {
    let mut seed = 7;
    let frames: Vec<[f64; 2]> = (0..RATE * 10)
        .map(|_| [noise(&mut seed), noise(&mut seed)].map(|sample| sample * 0.1))
        .collect();
    let mut meter = Meter::new(f64::from(RATE), 2);
    meter.add(&frames);
    let spectrum = meter.finish().spectrum;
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
fn a_song_on_the_curve_of_its_style_stays_unchanged() {
    for style in STYLES {
        let curve = style.curve();
        let on_curve = [
            Measure::Bass,
            Measure::Warmth,
            Measure::Presence,
            Measure::Air,
        ]
        .map(|measure| curve.level(measure.range()).unwrap());
        let gains = balance(&tone(on_curve), options(Preset::Balanced, style));
        assert_eq!(gains, [0.0; 4], "{style:?}");
    }
}

#[test]
fn styles_stay_within_the_limits_of_the_preset() {
    let mut seed = 3;
    for preset in PRESETS {
        let most = balance(&tone([-60.0; 4]), options(preset, Style::Neutral));
        let least = balance(&tone([60.0; 4]), options(preset, Style::Neutral));
        for _ in 0..500 {
            let profile = tone([0; 4].map(|_| 20.0 * noise(&mut seed)));
            for style in STYLES {
                let gains = balance(&profile, options(preset, style));
                for band in 0..4 {
                    assert!(
                        (least[band]..=most[band]).contains(&gains[band]),
                        "{preset:?} {style:?} {gains:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn styles_change_what_a_song_gets() {
    let song = tone([10.0, 0.0, -4.0, -7.0]);
    let presence = |style| balance(&song, options(Preset::Clear, style))[2];
    assert!(presence(Style::Pop) > presence(Style::HipHop));
    let bass = |style| balance(&song, options(Preset::Punchy, style))[0];
    assert!(bass(Style::HipHop) > bass(Style::Acoustic));
}
