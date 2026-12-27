//! The control of the low end towards own curves, with synthetic signals.
use super::{
    tests::{low, master, profile, song, FITTING},
    *,
};
use crate::mastering::{
    own_curves::measure::sound,
    profile::tone::BANDS,
    tests::{noise, tone, write, Studio, RATE},
    track_plan::Role,
    Amount, OwnCurve, Preset,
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
            side: None,
        }),
        low_end: Amount(100),
        ..Options::default()
    }
}

/// The curve that the app computes from `frames`.
fn reference(frames: &Block) -> Curve {
    let studio = Studio::new();
    write(&studio.source(), WaveFormat::Float32, RATE, 2, frames);
    sound(&studio.source(), &studio.work).unwrap().levels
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

/// A held bass and a quiet hiss under short hits, the first one after `offset` seconds. The hiss is
/// as loud per hertz at every sample rate.
struct Beat {
    rate: u32,
    beats: f64,
    offset: f64,
    hit: f64,
    hiss: f64,
}

impl Beat {
    fn profile(&self) -> Profile {
        let rate = f64::from(self.rate);
        let mut seed = 3;
        let hiss = self.hiss * (rate / f64::from(RATE)).sqrt();
        let frames = (0..self.rate * 8)
            .map(|frame| {
                let time = f64::from(frame) / rate;
                let since = (time - self.offset).rem_euclid(60.0 / self.beats);
                let sine = |hz: f64, time: f64| (TAU * hz * time).sin();
                let held = 0.04 * sine(60.0, time) + 0.003 * sine(1_000.0, time);
                let hit = 0.5 * (-100.0 * since).exp() * sine(self.hit, since);
                [held + hit + hiss * noise(&mut seed); 2]
            })
            .collect();
        profile(&frames, self.rate)
    }
}

/// How the low end and the four ranges of the equalizer of `song` differ from the curve of
/// `reference`, and how much its gains do from those of a song on that curve, in decibels.
fn differences(song: &Profile, reference: &Profile) -> Vec<f64> {
    let options = Options {
        preset: Preset::Punchy,
        style_amount: Amount(100),
        ..towards(reference.even.spectrum)
    };
    let gains = |song: &Profile| balance(song, options.preset, &options.goal(song));
    let level = |song: &Profile, range| song.even.spectrum.level(range).unwrap();
    let ranges = BANDS.map(|range| level(song, range) - level(reference, range));
    let gains = gains(song).into_iter().zip(gains(reference));
    std::iter::once(excess(song, options).unwrap())
        .chain(ranges)
        .chain(gains.map(|(gain, fitting)| gain - fitting))
        .collect()
}

/// The same recording 20 milliseconds later, with hits that once fell between two windows.
#[test]
fn a_song_that_starts_a_moment_later_lies_on_its_own_curve() {
    let beat = |offset| {
        Beat {
            rate: 48_000,
            beats: 128.0,
            offset,
            hit: 1_000.0,
            hiss: 0.0,
        }
        .profile()
    };
    let differences = differences(&beat(0.02), &beat(0.0));
    assert!(
        differences.iter().all(|by| by.abs() < 0.2),
        "{differences:?}"
    );
}

/// Against a reference of the same sample rate only the places of the hits differ. The low end also
/// has to come close to one of another sample rate.
#[test]
fn the_distance_to_an_own_curve_hardly_depends_on_where_the_hits_fall() {
    for (hit, beats) in [(1_000.0, 88.0), (1_000.0, 128.0), (60.0, 88.0)] {
        let beat = |rate, offset| {
            Beat {
                rate,
                beats,
                offset,
                hit,
                hiss: 0.002,
            }
            .profile()
        };
        let common = beat(44_100, 0.0);
        for rate in [44_100, 48_000, 96_000] {
            let reference = beat(rate, 0.0);
            for offset in [0.02, 0.3] {
                let song = beat(rate, offset);
                let same = differences(&song, &reference);
                let other = differences(&song, &common);
                assert!(
                    same.iter().all(|by| by.abs() < 0.5),
                    "{hit} {beats} {rate}: {same:?}"
                );
                assert!(other[0].abs() < 1.0, "{hit} {beats} {rate}: {other:?}");
            }
        }
    }
}
