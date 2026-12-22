//! The control of the low end towards own curves, with synthetic signals.
use super::{
    tests::{kicks, low, master, profile, song, FITTING},
    *,
};
use crate::mastering::{
    own_curves::measure::curve,
    tests::{tone, write, Studio, RATE},
    track_plan::Role,
    Amount, OwnCurve,
};
use crate::stems::wave::WaveFormat;
use std::f64::consts::TAU;
use uuid::Uuid;

/// The song itself and its bass track.
const WAYS: [Option<Role>; 2] = [None, Some(Role::Bass)];

fn towards(levels: Curve) -> Options {
    Options {
        curve: Some(OwnCurve {
            id: Uuid::nil(),
            levels,
        }),
        low_end: Amount(100),
        ..Options::default()
    }
}

/// The curve that the app computes from `frames`.
fn reference(frames: &Block) -> Curve {
    let studio = Studio::new();
    write(&studio.source(), WaveFormat::Float32, RATE, 2, frames);
    curve(&studio.source(), &studio.work).unwrap()
}

/// The master of `frames` with the control of the low end at 0 and at 100 %.
fn off_and_on(frames: &Block, role: Option<Role>, options: Options) -> [Block; 2] {
    [Amount::OFF, Amount(100)].map(|low_end| {
        let options = Options {
            low_end,
            tracks: role.is_some(),
            ..options
        };
        master(frames, role, options).1
    })
}

/// How far the control lowers the tone at 60 Hz in the master compared with the mids.
fn lowered(frames: &Block, role: Option<Role>, options: Options) -> f64 {
    let [off, on] = off_and_on(frames, role, options)
        .map(|master| low(&master, RATE, 4.0, 9.0) - tone(&master, 2_000.0, RATE));
    off - on
}

/// The smoothed spectrum reads a sub at 31 Hz several decibels too low.
#[test]
fn a_song_with_much_sub_stays_as_it_is_with_itself_as_the_curve() {
    let sub: Block = song(RATE, 10.0, |_| 0.0)
        .into_iter()
        .enumerate()
        .map(|(frame, pair)| {
            let low = 0.3 * (TAU * 31.0 * frame as f64 / f64::from(RATE)).sin();
            pair.map(|sample| sample + low)
        })
        .collect();
    let (levels, profile) = (reference(&sub), profile(&sub, RATE));
    let options = towards(levels);
    let misread = profile.low.as_ref().unwrap().level - levels.level(RANGE).unwrap();
    assert!(misread > 1.0, "{misread}");
    let distance = excess(&profile, options).unwrap();
    assert!(distance.abs() < 0.01, "{distance} {misread}");
    for role in WAYS {
        let [off, on] = off_and_on(&sub, role, options);
        assert!(off == on, "{role:?}");
        let neutral = Options {
            curve: None,
            ..options
        };
        let [off, on] = off_and_on(&sub, role, neutral);
        assert!(off != on, "{role:?}");
    }
}

#[test]
fn a_curve_with_less_bass_than_the_style_lowers_more() {
    let frames = song(RATE, 10.0, |_| FITTING * amplitude(5.0));
    let thin = towards(reference(&song(RATE, 10.0, |_| FITTING * amplitude(-3.0))));
    let neutral = Options {
        curve: None,
        ..thin
    };
    for role in WAYS {
        let [neutral, thin] = [neutral, thin].map(|options| lowered(&frames, role, options));
        assert!(neutral > 0.5 && thin > neutral + 1.5, "{neutral} {thin}");
    }
}

#[test]
fn a_curve_without_every_band_of_the_low_end_lowers_nothing() {
    let frames = song(RATE, 10.0, |_| FITTING * amplitude(12.0));
    for lowest in [35.0, 200.0] {
        let options = towards(Curve::from_fn(|hz| (hz > lowest).then_some(0.0)));
        assert!(Settings::new(&profile(&frames, RATE), options).is_none());
        for role in WAYS {
            let [off, on] = off_and_on(&frames, role, options);
            assert!(off == on, "{lowest} {role:?}");
        }
    }
}

/// The reference has another sample rate and other places of the beats than most of the songs.
#[test]
fn the_distance_to_an_own_curve_hardly_depends_on_where_the_beats_fall() {
    for (hz, beats) in [(40.0, 70.0), (60.0, 70.0), (60.0, 88.0), (60.0, 128.0)] {
        let options = towards(profile(&kicks(RATE, beats, 0.0, hz), RATE).spectrum);
        for rate in [44_100, 48_000, 96_000] {
            let distances = [0.0, 0.17, 0.3, 0.41].map(|offset| {
                excess(&profile(&kicks(rate, beats, offset, hz), rate), options).unwrap()
            });
            let near = |distance: &f64| distance.abs() < 1.0;
            assert!(
                distances.iter().all(near),
                "{hz} {beats} {rate}: {distances:?}"
            );
        }
    }
}
