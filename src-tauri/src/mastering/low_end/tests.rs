//! The control of the low end, with synthetic signals.
use super::*;
use crate::{
    mastering::{
        profile::Meter,
        tests::{noise, read, separate, tone, write, Studio, RATE},
        track_plan::Role,
        track_tests::{assert_on_the_sample, options as on_tracks},
        Amount, Maximizer, Style, Treatment,
    },
    stems::wave::WaveFormat,
};
use std::f64::consts::TAU;

/// The amplitude of a sine at 60 Hz that puts the low end of `song` on the neutral curve.
pub(super) const FITTING: f64 = 0.032;

/// A body of noise over a tone at 60 Hz, whose amplitude follows `level` over the seconds.
pub(super) fn song(rate: u32, seconds: f64, level: impl Fn(f64) -> f64) -> Block {
    let mut seed = 5;
    let mut body = Biquad::new(eq(Band::HighPass, 400.0, 0.0, f64::from(rate)));
    (0..(seconds * f64::from(rate)) as usize)
        .map(|frame| {
            let time = frame as f64 / f64::from(rate);
            let mut pair = [0.12 * noise(&mut seed), 0.12 * noise(&mut seed)];
            body.process(&mut pair);
            let low = level(time) * (TAU * 60.0 * time).sin();
            pair.map(|sample| sample + low)
        })
        .collect()
}

/// Notes of half a second. Every fourth one is 8 dB louder than a fitting low end.
fn booming(time: f64) -> f64 {
    if (time * 2.0) as u32 % 4 == 3 {
        FITTING * amplitude(8.0)
    } else {
        FITTING * 0.7
    }
}

/// Hits of 100 ms on every beat over a steady tone, together as loud as a fitting low end.
fn kick_and_bass(time: f64) -> f64 {
    FITTING * (0.7 + 1.4 * (-(time * 2.0).fract() * 10.0).exp())
}

fn options(amount: u8) -> Options {
    Options {
        style: Some(Style::Neutral),
        low_end: Amount(amount),
        ..Options::default()
    }
}

pub(super) fn profile(frames: &Block, rate: u32) -> Profile {
    let mut meter = Meter::new(f64::from(rate), 2);
    meter.add(frames);
    meter.finish()
}

/// `frames` after the control of their low end.
fn controlled(frames: &Block, rate: u32, amount: u8) -> Block {
    let mut result = frames.clone();
    let settings = Settings::new(&profile(frames, rate), options(amount));
    if let Some(mut stage) = LowEnd::stage(settings, 0, f64::from(rate)) {
        stage.process(&mut result);
    }
    result
}

/// The level of the low tone in `frames` between two moments, in seconds.
pub(super) fn low(frames: &Block, rate: u32, from: f64, to: f64) -> f64 {
    let at = |time: f64| (time * f64::from(rate)) as usize;
    tone(&frames[at(from)..at(to)].to_vec(), 60.0, rate)
}

#[test]
fn a_low_end_that_fits_stays_bit_identical_at_every_strength() {
    for rate in [44_100, 48_000] {
        for frames in [
            song(rate, 12.0, |_| FITTING),
            song(rate, 12.0, kick_and_bass),
        ] {
            let level = profile(&frames, rate).low.unwrap().level;
            let target = Style::Neutral.curve().level(RANGE).unwrap();
            assert!((level - target).abs() < 1.5, "{level} {target}");
            for amount in [1, 50, 100] {
                assert!(controlled(&frames, rate, amount) == frames, "{rate}");
            }
        }
    }
}

#[test]
fn a_low_end_below_the_curve_is_never_lowered_or_raised() {
    let frames = song(RATE, 8.0, |time| booming(time) / 4.0);
    assert!(controlled(&frames, RATE, 100) == frames);
}

#[test]
fn too_much_low_end_moves_towards_the_curve_but_never_below_it() {
    for rate in [44_100, 48_000] {
        let frames = song(rate, 12.0, |_| FITTING * amplitude(7.0));
        let level = |amount| {
            let result = controlled(&frames, rate, amount);
            low(&result, rate, 4.0, 11.0) - low(&frames, rate, 4.0, 11.0)
        };
        let levels = [0, 25, 50, 75, 100].map(level);
        assert_eq!(levels[0], 0.0);
        assert!(
            levels.windows(2).all(|pair| pair[1] < pair[0] - 0.5),
            "{levels:?}"
        );
        assert!((-4.8..-3.0).contains(&levels[4]), "{levels:?}");
    }
}

#[test]
fn no_low_end_loses_more_than_the_limit() {
    let frames = song(RATE, 12.0, |_| FITTING * amplitude(16.0));
    let result = controlled(&frames, RATE, 100);
    let change = low(&result, RATE, 4.0, 11.0) - low(&frames, RATE, 4.0, 11.0);
    assert!((-LIMIT - 0.01..-LIMIT + 0.6).contains(&change), "{change}");
}

#[test]
fn a_booming_note_comes_closer_to_the_others_which_stay() {
    let frames = song(RATE, 12.0, booming);
    let result = controlled(&frames, RATE, 100);
    let change = |from: f64, to: f64| low(&result, RATE, from, to) - low(&frames, RATE, from, to);
    assert!(change(7.75, 8.0) < -1.5, "{}", change(7.75, 8.0));
    assert!(change(7.0, 7.4).abs() < 0.1, "{}", change(7.0, 7.4));
    let after = change(8.0, 8.1);
    assert!((-1.2..0.05).contains(&after), "{after}");
    assert!(change(8.05, 8.3).abs() < 0.05, "{}", change(8.05, 8.3));
}

/// `beats` per minute of hits at `hz` over a steady body, the first one after `offset` seconds.
pub(super) fn kicks(rate: u32, beats: f64, offset: f64, hz: f64) -> Block {
    (0..rate * 14)
        .map(|frame| {
            let time = f64::from(frame) / f64::from(rate);
            let since = (time - offset).rem_euclid(60.0 / beats);
            let hit = if since < 0.15 {
                (TAU * since / 0.3).sin() * (TAU * hz * since).sin()
            } else {
                0.0
            };
            [0.3 * hit + 0.1 * (TAU * 1_000.0 * time).sin(); 2]
        })
        .collect()
}

#[test]
fn the_measurement_does_not_depend_on_where_the_beats_fall() {
    for beats in [70.0, 88.0, 128.0] {
        let levels: Vec<f64> = [44_100, 48_000, 96_000]
            .into_iter()
            .flat_map(|rate| [0.0, 0.17, 0.3, 0.41].map(|offset| (rate, offset)))
            .map(|(rate, offset)| {
                profile(&kicks(rate, beats, offset, 60.0), rate)
                    .low
                    .unwrap()
                    .level
            })
            .collect();
        let most = levels.iter().copied().fold(f64::MIN, f64::max);
        let least = levels.iter().copied().fold(f64::MAX, f64::min);
        assert!(most - least < 0.4, "{beats}: {levels:?}");
    }
}

#[test]
fn a_louder_passage_with_the_same_balance_keeps_its_bass() {
    let frames: Block = song(RATE, 24.0, |_| FITTING)
        .into_iter()
        .enumerate()
        .map(|(frame, pair)| {
            let loud = (12.03..17.57).contains(&(frame as f64 / f64::from(RATE)));
            let gain = if loud { 12.0 } else { 0.0 };
            pair.map(|sample| sample * amplitude(gain))
        })
        .collect();
    assert!(controlled(&frames, RATE, 100) == frames);
}

/// A held bass at 50 Hz and a tone at 1 kHz under a snare that fades by `fade` per second.
struct Beat {
    seconds: u32,
    /// Between two hits, in seconds.
    interval: f64,
    /// Of the first hit, in seconds.
    offset: f64,
    fade: f64,
    bass: f64,
    body: f64,
}

/// As sparse as a beat gets, on the neutral curve while the level changes as in `late_and_loud`.
const SPARSE: Beat = Beat {
    seconds: 48,
    interval: 1.5,
    offset: 0.0,
    fade: 20.0,
    bass: 0.01528,
    body: 0.003,
};

fn late_and_loud(time: f64) -> f64 {
    if time < 42.0 {
        0.5
    } else {
        2.0
    }
}

impl Beat {
    /// The beat, whose level follows `gain` over the seconds.
    fn play(&self, gain: impl Fn(f64) -> f64) -> Block {
        let rate = f64::from(RATE);
        let (mut seed, mut last) = (42, f64::MAX);
        let mut snare = [(Band::LowPass, 3_500.0), (Band::HighPass, 500.0)]
            .map(|(band, hz)| Biquad::new(eq(band, hz, 0.0, rate)));
        (0..RATE * self.seconds)
            .map(|frame| {
                let time = f64::from(frame) / rate;
                let since = (time - self.offset).rem_euclid(self.interval);
                if since < last {
                    seed = 42;
                }
                last = since;
                let mut hit = [0.5 * noise(&mut seed) * (-self.fade * since).exp(); 2];
                snare.iter_mut().for_each(|filter| filter.process(&mut hit));
                let held = self.bass * (TAU * 50.0 * time).sin();
                let body = self.body * (TAU * 1_000.0 * time).sin();
                hit.map(|hit| (hit + held + body) * gain(time))
            })
            .collect()
    }
}

/// The least and the most change of the held bass in `frames` at 100 %, over every tenth of a
/// second between two moments.
fn held(frames: &Block, from: f64, to: f64) -> (f64, f64) {
    let result = controlled(frames, RATE, 100);
    let step = RATE as usize / 10;
    let at = |time: f64| (time * 10.0).round() as usize;
    (at(from)..at(to))
        .map(|index| index * step..(index + 1) * step)
        .map(|part| {
            let level = |frames: &Block| tone(&frames[part.clone()].to_vec(), 50.0, RATE);
            level(&result) - level(frames)
        })
        .fold((f64::MAX, f64::MIN), |(least, most), change| {
            (least.min(change), most.max(change))
        })
}

#[test]
fn a_louder_section_over_a_sparse_beat_keeps_its_bass() {
    let frames = SPARSE.play(late_and_loud);
    let level = profile(&frames, RATE).low.unwrap().level;
    let target = Style::Neutral.curve().level(RANGE).unwrap();
    assert!((level - target).abs() < 0.1, "{level} {target}");
    assert!(controlled(&frames, RATE, 100) == frames);
}

#[test]
fn single_hits_do_not_pump_a_lowered_bass() {
    let loud = Beat {
        bass: SPARSE.bass * amplitude(6.0),
        ..SPARSE
    };
    let (least, most) = held(&loud.play(late_and_loud), 43.6, 46.6);
    assert!(most < -1.0 && most - least < 0.5, "{least} {most}");
}

/// Tempos that share no grid with the measured steps, each with its first hit elsewhere. The bass
/// follows the tempo, because more hits make a louder body.
#[test]
fn a_steady_beat_of_any_tempo_lowers_a_held_bass_steadily() {
    let changes = [
        (60.3, 0.171),
        (88.1, 0.037),
        (113.9, 0.0),
        (148.99, 0.0),
        (150.0, 0.171),
        (179.9, 0.037),
    ]
    .map(|(tempo, offset)| {
        let beat = Beat {
            seconds: 16,
            interval: 60.0 / tempo,
            offset,
            fade: 12.0,
            bass: 0.1 * (tempo / 150.0_f64).sqrt(),
            body: 0.01,
        };
        held(&beat.play(|_| 1.0), 1.0, 15.0)
    });
    let steady = |&(least, most): &(f64, f64)| most < -1.0 && least > -5.5 && most - least < 0.5;
    assert!(changes.iter().all(steady), "{changes:?}");
}

/// Two seconds of near silence before and after the drop make its ends as hard as they get.
#[test]
fn a_balanced_drop_keeps_its_bass_up_to_its_ends() {
    for (tempo, length) in [(150.0, 2.0), (148.99, 4.0), (97.3, 6.0), (150.0, 8.0)] {
        let beat = Beat {
            seconds: 36,
            interval: 60.0 / tempo,
            fade: 12.0,
            bass: 0.039 * (tempo / 150.0_f64).sqrt(),
            ..SPARSE
        };
        let (from, to) = (14.037, 14.037 + length);
        let frames = beat.play(|time| {
            if (from..to).contains(&time) {
                1.0
            } else if (from - 2.0..to + 2.0).contains(&time) {
                0.0625
            } else {
                0.25
            }
        });
        let (least, _) = held(&frames, 1.0, 35.0);
        assert!(least > -0.5, "{tempo} {length}: {least}");
    }
}

#[test]
fn bass_on_its_own_may_stay_as_loud_as_in_the_rest_of_the_song() {
    let frames: Block = song(RATE, 16.0, |_| FITTING)
        .into_iter()
        .enumerate()
        .map(|(frame, pair)| {
            let time = frame as f64 / f64::from(RATE);
            if (6.0..10.0).contains(&time) {
                [FITTING * (TAU * 60.0 * time).sin(); 2]
            } else {
                pair
            }
        })
        .collect();
    assert!(controlled(&frames, RATE, 100) == frames);
}

#[test]
fn a_fitting_kick_after_a_loud_note_keeps_its_level() {
    let level = |time: f64| match time {
        6.0..6.5 => FITTING * amplitude(10.0),
        6.55..6.7 => FITTING * amplitude(6.0),
        6.5..7.0 => 0.0,
        _ => FITTING,
    };
    let frames = song(RATE, 12.0, level);
    let result = controlled(&frames, RATE, 100);
    let change = low(&result, RATE, 6.55, 6.7) - low(&frames, RATE, 6.55, 6.7);
    assert!((-1.0..0.05).contains(&change), "{change}");
}

/// The louder bass meets the limit, the quieter one keeps the detector moving.
#[test]
fn a_lowered_note_is_not_distorted() {
    let notes = [31.0, 36.0, 41.0, 50.0, 62.0, 80.0];
    for (hz, bass) in notes.into_iter().flat_map(|hz| [(hz, 0.4), (hz, 0.077)]) {
        let frames: Block = (0..RATE as usize * 6)
            .map(|frame| {
                let time = frame as f64 / f64::from(RATE);
                [bass * (TAU * hz * time).sin() + 0.03 * (TAU * 1_000.0 * time).sin(); 2]
            })
            .collect();
        let result = controlled(&frames, RATE, 100)[3 * RATE as usize..].to_vec();
        let reference = frames[3 * RATE as usize..].to_vec();
        let distance = tone(&result, 3.0 * hz, RATE) - tone(&result, hz, RATE);
        assert!(distance < -52.0, "{hz} {bass}: {distance}");
        assert!(
            tone(&result, hz, RATE) - tone(&reference, hz, RATE) < -2.0,
            "{hz} {bass}"
        );
    }
}

#[test]
fn the_attack_of_a_kick_loses_less_than_its_body() {
    let hit = |time: f64| {
        let since = (time * 2.0).fract() / 2.0;
        FITTING * amplitude(19.0) * (-since * 12.0).exp()
    };
    let frames = song(RATE, 12.0, hit);
    let result = controlled(&frames, RATE, 100);
    let change = |from: f64, to: f64| low(&result, RATE, from, to) - low(&frames, RATE, from, to);
    let (attack, body) = (change(8.0, 8.05), change(8.05, 8.2));
    assert!(body < -2.0, "{body}");
    assert!((-1.5..0.0).contains(&attack), "{attack}");
}

#[test]
fn the_filter_raises_no_frequency_and_leaves_the_mids_alone() {
    let settings = Settings {
        threshold: -200.0,
        share: 0.5,
        body: Arc::from([]),
    };
    for hz in [30.0, 60.0, 120.0, 200.0, 300.0, 500.0, 1_000.0] {
        let frames: Block = (0..RATE as usize)
            .map(|frame| [(TAU * hz * frame as f64 / f64::from(RATE)).sin(); 2])
            .collect();
        let mut result = frames.clone();
        LowEnd::new(settings.clone(), 0, f64::from(RATE)).process(&mut result);
        let change = tone(&result, hz, RATE) - tone(&frames, hz, RATE);
        assert!(change < 0.02, "{hz}: {change}");
        assert!(hz < 300.0 || change > -0.5, "{hz}: {change}");
    }
}

#[test]
fn both_channels_share_one_gain() {
    let mut frames = song(RATE, 8.0, |_| FITTING * amplitude(8.0));
    frames.iter_mut().for_each(|pair| pair[1] = -0.5 * pair[0]);
    let result = controlled(&frames, RATE, 100);
    assert!(result != frames);
    assert!(result
        .iter()
        .all(|pair| (pair[1] + 0.5 * pair[0]).abs() < 1e-12));
}

#[test]
fn silence_stays_as_it_is() {
    for frames in [vec![[0.0; 2]; 200_000], Block::new()] {
        assert!(controlled(&frames, RATE, 100) == frames);
    }
}

#[test]
fn what_the_equalizer_lowers_later_is_left_to_it() {
    let frames = song(RATE, 8.0, |_| FITTING * amplitude(8.0));
    let profile = profile(&frames, RATE);
    let threshold = |options| Settings::new(&profile, options).unwrap().threshold;
    let acoustic = Options {
        style: Some(Style::Acoustic),
        ..options(100)
    };
    let [bass, ..] = balance(&profile, acoustic.preset, &acoustic.goal(&profile.spectrum));
    assert!(bass < -0.5, "{bass}");
    let curve = |style: Style| style.curve().level(RANGE).unwrap();
    let moved = curve(Style::Acoustic) - curve(Style::Neutral);
    assert!((threshold(acoustic) - threshold(options(100)) - moved + bass).abs() < 1e-9);
}

#[test]
fn the_low_notes_of_the_measurement_are_not_read_too_low() {
    for hz in [31.25, 40.0, 50.0, 80.0, 120.0] {
        let frames: Block = (0..RATE as usize * 8)
            .map(|frame| {
                let time = frame as f64 / f64::from(RATE);
                [0.1 * (TAU * hz * time).sin() + 0.1 * (TAU * 1_000.0 * time).sin(); 2]
            })
            .collect();
        let level = profile(&frames, RATE).low.unwrap().level;
        // One of 7 thirds against one of 7 thirds of an octave of the body.
        assert!(level.abs() < 0.5, "{hz}: {level}");
    }
}

/// The master of `frames`, of the song itself or with them as its only track.
pub(super) fn master(frames: &Block, role: Option<Role>, options: Options) -> (f64, Block) {
    let studio = Studio::new();
    write(&studio.source(), WaveFormat::Float32, RATE, 2, frames);
    let tracks = role.map(|role| separate(&studio, role.name(), frames));
    let (measured, target) = studio.master_with(tracks.as_deref(), options);
    (measured.after.true_peak, read(&target))
}

#[test]
fn separated_tracks_control_the_bass_and_nothing_twice() {
    let frames = song(RATE, 10.0, |_| FITTING * amplitude(8.0));
    let change = |role: Option<Role>| {
        let options = |amount| Options {
            tracks: role.is_some(),
            ..options(amount)
        };
        let [off, on] = [0, 100].map(|amount| {
            let (_, result) = master(&frames, role, options(amount));
            low(&result, RATE, 4.0, 9.0) - tone(&result, 2_000.0, RATE)
        });
        on - off
    };
    let (song, bass) = (change(None), change(Some(Role::Bass)));
    assert!(song < -2.0, "{song}");
    assert!((song - bass).abs() < 0.7, "{song} {bass}");
    assert_eq!(change(Some(Role::Drums)), 0.0);
}

#[test]
fn a_controlled_bass_track_stays_on_the_sample() {
    let options = Options {
        low_end: Amount(100),
        ..on_tracks(Treatment::default())
    };
    let track = song(RATE, 6.0, |_| FITTING * amplitude(9.0));
    assert_on_the_sample(&track, Role::Bass, options);
}

#[test]
fn a_master_stays_below_the_peak_limit_of_every_target() {
    use crate::mastering::LoudnessTarget;
    let frames = song(RATE, 6.0, |time| 6.0 * booming(time));
    for (loudness, limit) in [
        (LoudnessTarget::Preset, -1.0),
        (LoudnessTarget::Streaming, -1.0),
        (LoudnessTarget::Loud, -2.0),
    ] {
        for maximizer in [Maximizer::Off, Maximizer::Clip] {
            let options = Options {
                loudness,
                maximizer,
                ..options(100)
            };
            let (peak, _) = master(&frames, None, options);
            assert!(peak <= limit, "{loudness:?} {maximizer:?}: {peak}");
        }
    }
}

#[test]
fn stored_options_without_the_control_leave_it_off() {
    let stored = r#"{"preset":"warm","style":"neutral","tracks":false}"#;
    let old: Options = serde_json::from_str(stored).unwrap();
    assert_eq!(old.low_end, Amount(0));
    assert_eq!(Options::default().low_end, Amount(50));
    let frames = song(RATE, 6.0, |_| FITTING * amplitude(8.0));
    let off = Options {
        preset: old.preset,
        ..options(0)
    };
    assert!(Settings::new(&profile(&frames, RATE), old).is_none());
    assert!(master(&frames, None, old).1 == master(&frames, None, off).1);
}

#[test]
fn a_control_beyond_its_limits_is_refused() {
    assert!(options(100).valid());
    assert!(!options(101).valid());
}
