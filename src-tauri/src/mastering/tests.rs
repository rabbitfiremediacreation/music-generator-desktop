mod targets;

use super::{
    audio::{Block, Sink, Source},
    profile::Meter,
    render::{measure, render, Measured},
    store::Outcome,
    track_tests::neutral,
    work::Work,
    LoudnessTarget, Maximizer, Mix, Options, Preset, Spectral, Treatment,
};
use crate::{error::Error, stems::wave::WaveFormat};
use std::{f64::consts::TAU, path::Path};
use tokio_util::sync::CancellationToken;

pub(super) const RATE: u32 = 44_100;
const MAXIMIZERS: [Maximizer; 4] = [
    Maximizer::Off,
    Maximizer::Adaptive,
    Maximizer::Clip,
    Maximizer::Bands,
];

pub(super) fn write(path: &Path, format: WaveFormat, rate: u32, channels: u16, frames: &Block) {
    let mut sink = Sink::create(path, format, frames.len() as u64, rate, channels).unwrap();
    sink.write(frames).unwrap();
    sink.finish().unwrap();
}

pub(super) fn read(path: &Path) -> Block {
    Source::read_all(path).unwrap()
}

/// Noise that a seed repeats exactly, between -1 and 1.
pub(super) fn noise(seed: &mut u32) -> f64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    f64::from(*seed) / f64::from(u32::MAX) * 2.0 - 1.0
}

/// A beat with bass, chords and hiss. `side` is the level of everything that differs left and right.
pub(super) fn music(seconds: f64, rate: u32, level: f64, side: f64) -> Block {
    let rate = f64::from(rate);
    let mut seed = 7;
    (0..(seconds * rate) as usize)
        .map(|frame| {
            let time = frame as f64 / rate;
            let beat = (time * 2.0).fract() / 2.0;
            let sine = |frequency: f64| (TAU * frequency * time).sin();
            let kick = 0.5 * (-beat * 18.0).exp() * sine(55.0);
            let chord = 0.12 * (sine(220.0) + sine(277.2) + sine(659.3) + sine(1318.5));
            let wide = side * (0.1 * sine(440.0) + 0.05 * sine(3520.0) + 0.05 * noise(&mut seed));
            let mid = kick + 0.2 * sine(80.0) + chord + 0.04 * noise(&mut seed);
            [level * (mid + wide), level * (mid - wide)]
        })
        .collect()
}

pub(super) struct Studio {
    pub folder: tempfile::TempDir,
    pub work: Work,
}

impl Studio {
    pub fn new() -> Self {
        Self {
            folder: tempfile::tempdir().unwrap(),
            work: Work::new(CancellationToken::new()),
        }
    }

    pub fn source(&self) -> std::path::PathBuf {
        self.folder.path().join("source.wav")
    }

    /// Master the source in stereo and return measurements and the finished file.
    fn master(&self, options: Options) -> (Measured, std::path::PathBuf) {
        self.master_with(None, options)
    }

    pub fn master_with(
        &self,
        tracks: Option<&Path>,
        options: Options,
    ) -> (Measured, std::path::PathBuf) {
        let target = self.folder.path().join("master.wav");
        let measured = render(
            &self.source(),
            tracks,
            self.folder.path(),
            &target,
            options,
            None,
            &self.work,
        )
        .unwrap();
        (measured, target)
    }
}

fn preset(preset: Preset) -> Options {
    Options {
        preset,
        ..Options::default()
    }
}

/// Level of one frequency in decibels, over both channels.
pub(super) fn tone(frames: &Block, frequency: f64, rate: u32) -> f64 {
    let (mut real, mut imaginary) = (0.0, 0.0);
    for (frame, pair) in frames.iter().enumerate() {
        let angle = TAU * frequency * frame as f64 / f64::from(rate);
        real += (pair[0] + pair[1]) * angle.cos();
        imaginary += (pair[0] + pair[1]) * angle.sin();
    }
    20.0 * ((real * real + imaginary * imaginary).sqrt() / frames.len() as f64).log10()
}

#[test]
fn every_preset_reaches_its_loudness_below_the_peak_limit_and_keeps_the_length() {
    let studio = Studio::new();
    write(
        &studio.source(),
        WaveFormat::Pcm24,
        RATE,
        2,
        &music(4.0, RATE, 0.2, 0.3),
    );
    let original = std::fs::read(studio.source()).unwrap();
    for (choice, loudness) in [
        (Preset::Balanced, -14.0),
        (Preset::Punchy, -11.5),
        (Preset::Warm, -14.0),
        (Preset::Clear, -14.0),
    ] {
        let (measured, target) = studio.master(preset(choice));
        let after = measure(&target, &studio.work).unwrap();
        assert!(after.true_peak <= -1.0, "{choice:?}: {}", after.true_peak);
        assert!(measured.before.loudness < after.loudness);
        assert!(
            after.loudness.unwrap() <= loudness + 0.5,
            "{choice:?}: {after:?}"
        );
        let file = Source::open(&target).unwrap();
        assert_eq!(file.frames, 4 * u64::from(RATE));
        assert_eq!((file.rate, file.channels), (RATE, 2));
    }
    assert_eq!(std::fs::read(studio.source()).unwrap(), original);
}

#[test]
fn presets_move_the_tone_in_their_own_direction() {
    let studio = Studio::new();
    write(
        &studio.source(),
        WaveFormat::Pcm24,
        RATE,
        2,
        &music(4.0, RATE, 0.6, 0.3),
    );
    let [balanced, punchy, warm, clear] = [
        Preset::Balanced,
        Preset::Punchy,
        Preset::Warm,
        Preset::Clear,
    ]
    .map(|choice| studio.master(preset(choice)).0.after);
    assert!(warm.warmth > balanced.warmth + 1.0);
    assert!(clear.warmth < balanced.warmth - 0.5);
    assert!(clear.presence > warm.presence + 1.0);
    let density = |profile: &super::profile::Profile| profile.true_peak - profile.loudness.unwrap();
    assert!(density(&punchy) < density(&balanced) - 0.5);
    assert!(punchy.loudness > balanced.loudness.map(|level| level + 1.0));
}

#[test]
fn a_song_that_already_fits_passes_unchanged() {
    let studio = Studio::new();
    let mut seed = 3;
    let frames: Block = (0..RATE as usize * 6)
        .map(|_| [0.23, 0.23].map(|level| level * noise(&mut seed)))
        .collect();
    write(&studio.source(), WaveFormat::Pcm24, RATE, 2, &frames);
    let profile = measure(&studio.source(), &studio.work).unwrap();
    let options = Options {
        spectral: Spectral::Off,
        ..Options::default()
    };
    let gain = 10f64.powf((options.preset.target().loudness - profile.loudness.unwrap()) / 20.0);
    let fitting: Block = frames.iter().map(|pair| pair.map(|s| s * gain)).collect();
    write(&studio.source(), WaveFormat::Pcm24, RATE, 2, &fitting);
    let (_, target) = studio.master(options);
    let most = read(&target)
        .iter()
        .zip(&read(&studio.source()))
        .flat_map(|(after, before)| [after[0] - before[0], after[1] - before[1]])
        .fold(0.0_f64, |most, change| most.max(change.abs()));
    assert!(most < 1e-5, "{most}");
}

#[test]
fn widening_neither_changes_the_mono_sum_nor_the_bass() {
    let studio = Studio::new();
    write(
        &studio.source(),
        WaveFormat::Float32,
        RATE,
        2,
        &music(6.0, RATE, 0.2, 0.2),
    );
    let profile = measure(&studio.source(), &studio.work).unwrap();
    let mut wide = read(&studio.source());
    let before = wide.clone();
    let mut stage = super::width::Width::stage(5.0, &profile, f64::from(RATE)).unwrap();
    stage.process(&mut wide);
    let side = |frames: &Block| frames.iter().map(|p| (p[0] - p[1]).powi(2)).sum::<f64>();
    assert!(side(&wide) > side(&before) * 2.0);
    for (after, before) in wide.iter().zip(&before) {
        assert!((after[0] + after[1] - before[0] - before[1]).abs() < 1e-9);
    }
}

#[test]
fn the_spectral_filter_lowers_a_ringing_tone_and_spares_its_neighbours() {
    let studio = Studio::new();
    let mut seed = 11;
    let ringing = 6_200.0;
    let frames: Block = (0..RATE as usize * 6)
        .map(|frame| {
            let time = frame as f64 / f64::from(RATE);
            let sample = 0.05 * noise(&mut seed)
                + 0.1 * (TAU * ringing * time).sin()
                + 0.1 * (TAU * 440.0 * time).sin();
            [sample; 2]
        })
        .collect();
    write(&studio.source(), WaveFormat::Float32, RATE, 2, &frames);
    for (spectral, least) in [(Spectral::Gentle, 2.0), (Spectral::Strong, 4.0)] {
        let mut filtered = super::chain::Pass::open(
            &studio.source(),
            super::resonance::Resonance::stage(spectral.settings(), f64::from(RATE))
                .into_iter()
                .collect(),
            &studio.work,
        )
        .unwrap();
        let (mut after, mut block) = (Block::new(), Block::new());
        while filtered.read(&mut block).is_ok() && !block.is_empty() {
            after.extend(&block);
        }
        let change = |hz: f64| tone(&after, hz, RATE) - tone(&frames, hz, RATE);
        assert!(
            change(ringing) < -least,
            "{spectral:?}: {}",
            change(ringing)
        );
        assert!(change(440.0).abs() < 0.3, "{}", change(440.0));
        let energy = |frames: &Block| frames.iter().map(|p| p[0] * p[0]).sum::<f64>();
        assert!(energy(&after) < energy(&frames));
    }
}

#[test]
fn every_maximizer_makes_the_master_louder_below_the_peak_limit() {
    let studio = Studio::new();
    let song = music(4.0, RATE, 0.5, 0.3);
    write(&studio.source(), WaveFormat::Pcm24, RATE, 2, &song);
    let loudness = MAXIMIZERS.map(|maximizer| {
        let (measured, target) = studio.master(Options {
            maximizer,
            ..Options::default()
        });
        assert_eq!(Source::open(&target).unwrap().frames, song.len() as u64);
        let after = measured.after;
        assert!(after.true_peak <= -1.0, "{maximizer:?}: {after:?}");
        after.loudness.unwrap()
    });
    for louder in &loudness[1..] {
        assert!(*louder > loudness[0] + 1.0, "{loudness:?}");
    }
}

#[test]
fn options_from_before_the_maximizer_leave_it_off() {
    let options: Options = serde_json::from_str(
        r#"{"preset":"warm","spectral":"off","tracks":false,"mix":{"vocals":0,"drums":0,"bass":0,"other":0}}"#,
    )
    .unwrap();
    assert_eq!(options.maximizer, Maximizer::Off);
}

#[test]
fn unusual_files_stay_valid() {
    let studio = Studio::new();
    let silence = vec![[0.0; 2]; RATE as usize];
    for (format, rate, channels, frames) in [
        (WaveFormat::Pcm16, RATE, 2, silence),
        (WaveFormat::Pcm16, 48_000, 2, music(2.0, 48_000, 0.3, 0.4)),
        (WaveFormat::Pcm24, 48_000, 1, music(2.0, 48_000, 0.3, 0.0)),
        (WaveFormat::Float32, 8_000, 2, music(2.0, 8_000, 0.3, 0.4)),
        (WaveFormat::Pcm16, RATE, 2, music(0.01, RATE, 0.3, 0.4)),
        (WaveFormat::Pcm24, RATE, 1, vec![[0.1; 2]]),
    ] {
        write(&studio.source(), format, rate, channels, &frames);
        let (_, target) = studio.master(Options::default());
        let file = Source::open(&target).unwrap();
        assert_eq!((file.rate, file.channels), (rate, channels));
        assert_eq!(file.frames, frames.len() as u64);
        assert!(read(&target).iter().flatten().all(|s| s.abs() <= 0.892));
    }
    assert!(Source::open(Path::new("missing.wav")).is_err());
}

#[test]
fn cancelling_stops_a_run() {
    let studio = Studio::new();
    write(
        &studio.source(),
        WaveFormat::Pcm16,
        RATE,
        2,
        &music(1.0, RATE, 0.3, 0.4),
    );
    studio.work.cancel.cancel();
    let stopped = render(
        &studio.source(),
        None,
        studio.folder.path(),
        &studio.folder.path().join("master.wav"),
        Options::default(),
        None,
        &studio.work,
    );
    assert!(matches!(stopped, Err(Error::Cancelled)));
}

#[test]
fn a_run_reports_its_progress_up_to_the_end() {
    let louder = Mix {
        vocals: 1.0,
        drums: 1.0,
        bass: 1.0,
        other: 1.0,
    };
    for (rate, mix, loudness) in [
        (RATE, louder, LoudnessTarget::Preset),
        (22_050, louder, LoudnessTarget::Preset),
        (48_000, louder, LoudnessTarget::Streaming),
        (48_000, Mix::default(), LoudnessTarget::Loud),
    ] {
        let studio = Studio::new();
        let song = music(1.0, rate, 0.3, 0.4);
        write(&studio.source(), WaveFormat::Pcm16, rate, 2, &song);
        let separated = separate(&studio, "drums", &music(1.0, RATE, 0.3, 0.4));
        for tracks in [None, Some(separated.as_path())] {
            let work = Work::new(CancellationToken::new());
            let mut progress = work.progress();
            let options = Options {
                mix,
                loudness,
                ..Options::default()
            };
            let target = studio.folder.path().join("master.wav");
            render(
                &studio.source(),
                tracks,
                studio.folder.path(),
                &target,
                options,
                None,
                &work,
            )
            .unwrap();
            assert!(progress.has_changed().unwrap());
            assert_eq!(*progress.borrow_and_update(), 100);
            assert_eq!(
                work.remaining(),
                0,
                "{rate} Hz, {loudness:?}, tracks: {}",
                tracks.is_some()
            );
        }
    }
}

/// Tracks at 44.1 kHz for a song at 48 kHz. Only the named track holds anything.
pub(super) fn separate(studio: &Studio, loud: &str, track: &Block) -> std::path::PathBuf {
    let folder = studio.folder.path().join("tracks");
    std::fs::create_dir_all(&folder).unwrap();
    for role in super::track_plan::ROLES {
        let silent = vec![[0.0; 2]; track.len()];
        let frames = if role.name() == loud { track } else { &silent };
        let file = folder.join(format!("{}.wav", role.name()));
        write(&file, WaveFormat::Float32, RATE, 2, frames);
    }
    folder
}

fn chirp(rate: u32) -> Block {
    let seconds = 4.0;
    (0..(seconds * f64::from(rate)) as usize)
        .map(|frame| {
            let time = frame as f64 / f64::from(rate);
            [0.2 * (TAU * (300.0 + 400.0 * time) * time).sin(); 2]
        })
        .collect()
}

#[test]
fn changes_of_resampled_tracks_meet_the_original_sample_by_sample() {
    let studio = Studio::new();
    let song = chirp(48_000);
    write(&studio.source(), WaveFormat::Float32, 48_000, 2, &song);
    let tracks = separate(&studio, "drums", &chirp(RATE));
    let options = Options {
        spectral: Spectral::Off,
        tracks: true,
        mix: Mix {
            drums: -3.0,
            ..Mix::default()
        },
        treatment: Treatment {
            drums: Some(neutral()),
            ..Treatment::default()
        },
        ..Options::default()
    };
    let (treated, _) = super::tracks::treat(
        &studio.source(),
        &super::memo::measured(&studio.source(), &studio.work).unwrap(),
        &tracks,
        studio.folder.path(),
        options,
        &studio.work,
    )
    .unwrap();
    let treated = read(&treated);
    assert_eq!(treated.len(), song.len());
    let inner = 4_800..song.len() - 4_800;
    let fit = |lag: usize| {
        let pairs = inner.clone().map(|i| (song[i][0], treated[i + lag - 8][0]));
        let (both, own) = pairs.clone().fold((0.0, 0.0), |(both, own), (a, b)| {
            (both + a * b, own + a * a)
        });
        let gain = both / own;
        (
            gain,
            pairs.map(|(a, b)| (b - gain * a).powi(2)).sum::<f64>() / own,
        )
    };
    let (gain, rest) = fit(8);
    assert!((20.0 * gain.log10() + 3.0).abs() < 0.01, "{gain}");
    assert!(rest < 1e-6, "{rest}");
    assert!((0..=16).all(|lag| fit(lag).1 >= rest));
}

#[test]
fn silent_tracks_leave_the_song_alone() {
    let studio = Studio::new();
    let song = music(3.0, 48_000, 0.2, 0.3);
    write(&studio.source(), WaveFormat::Float32, 48_000, 2, &song);
    let tracks = separate(&studio, "none", &vec![[0.0; 2]; 3 * RATE as usize]);
    let options = Options {
        tracks: true,
        ..Options::default()
    };
    let (_, with_tracks) = studio.master_with(
        Some(&tracks),
        Options {
            spectral: Spectral::Off,
            ..options
        },
    );
    let with_tracks = read(&with_tracks);
    let (_, stereo) = studio.master(Options {
        spectral: Spectral::Off,
        ..Options::default()
    });
    for (a, b) in with_tracks.iter().zip(&read(&stereo)) {
        assert!((a[0] - b[0]).abs() < 1e-5 && (a[1] - b[1]).abs() < 1e-5);
    }
}

/// The exact highest value between the frames, from the interpolation formula without any window.
fn exact_peak(frames: &Block) -> f64 {
    const STEPS: usize = 32;
    let signal = |at: f64| -> f64 {
        let value = |(index, pair): (usize, &[f64; 2])| {
            let distance = std::f64::consts::PI * (at - index as f64);
            let weight = if distance.abs() < 1e-9 {
                1.0
            } else {
                distance.sin() / distance
            };
            pair[0] * weight
        };
        frames.iter().enumerate().map(value).sum()
    };
    let loudest = (0..frames.len())
        .max_by(|a, b| frames[*a][0].abs().total_cmp(&frames[*b][0].abs()))
        .unwrap();
    (loudest.saturating_sub(20) * STEPS..(loudest + 20) * STEPS)
        .map(|step| signal(step as f64 / STEPS as f64).abs())
        .fold(0.0, f64::max)
}

/// Alternating samples that turn over in the middle let the signal swing far beyond them.
fn transient(length: usize, level: f64, center: usize) -> Block {
    let mut frames = vec![[0.0; 2]; 2 * center];
    for index in 0..length {
        let turned = usize::from(index >= length / 2);
        let sign = if (index + turned) % 2 == 0 { -1.0 } else { 1.0 };
        frames[center - length / 2 + index] = [sign * level; 2];
    }
    frames
}

#[test]
fn the_limiter_keeps_its_promise_for_peaks_between_the_samples() {
    let ceiling = 10f64.powf(-1.2 / 20.0);
    for length in [2, 4, 8, 12, 16] {
        for shift in 0..3 {
            let mut limited = transient(length, 0.8, 600);
            limited.rotate_right(shift * 40);
            assert!(exact_peak(&limited) > 1.0);
            for maximizer in MAXIMIZERS {
                let mut limited = limited.clone();
                for mut stage in maximizer.stages(1.0, ceiling, f64::from(RATE)) {
                    limited.extend(vec![[0.0; 2]; stage.latency()]);
                    stage.process(&mut limited);
                }
                let peak = 20.0 * exact_peak(&limited).log10();
                assert!(peak <= -1.0, "{maximizer:?}, {length} samples: {peak}");
                assert!(peak > -3.5, "{maximizer:?}, {length} samples: {peak}");
            }
        }
    }
}

fn profile(frames: &Block, channels: u16) -> super::profile::Profile {
    let mut meter = Meter::new(48_000.0, channels);
    meter.add(frames);
    meter.finish()
}

#[test]
fn a_mono_tone_counts_once_and_the_same_tone_on_both_sides_twice() {
    let tone: Block = (0..48_000 * 5)
        .map(|frame| [0.1 * (TAU * 997.0 * f64::from(frame) / 48_000.0).sin(); 2])
        .collect();
    let [mono, stereo] = [1, 2].map(|channels| profile(&tone, channels).loudness.unwrap());
    assert!((mono + 23.01).abs() < 0.05, "{mono}");
    assert!((stereo + 20.0).abs() < 0.05, "{stereo}");
}

#[test]
fn a_peak_in_the_last_frame_is_measured() {
    let mut frames = vec![[0.0; 2]; 4_800];
    frames[4_799] = [0.5; 2];
    let peak = profile(&frames, 2).true_peak;
    assert!((peak + 6.02).abs() < 0.1, "{peak}");
}
