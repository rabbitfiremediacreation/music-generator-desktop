use super::*;
use std::{collections::BTreeMap, f64::consts::TAU};

const FRAMES: u64 = 16_000;

/// Values that the realtime mixer reaches `latency` frames later.
#[derive(Deserialize)]
struct Reference {
    mode: String,
    latency: usize,
    samples: BTreeMap<u64, [f32; 2]>,
}

/// Kicks with a melody and cymbals on top. The realtime test builds the same signal.
fn write_music(target: &Path) {
    let mut audio = Vec::new();
    header(&mut audio, WaveFormat::Float32, FRAMES, RATE, 2).unwrap();
    for frame in 0..FRAMES {
        let tone = |hz: f64| (TAU * hz * frame as f64 / f64::from(RATE)).sin();
        let kick = tone(55.0) * (-((frame % 5_000) as f64) / 900.0).exp();
        for sample in [
            0.7 * kick + 0.3 * tone(900.0) + 0.2 * tone(7_000.0),
            0.7 * kick + 0.4 * tone(600.0),
        ] {
            audio.extend((sample as f32).to_le_bytes());
        }
    }
    std::fs::write(target, &audio).unwrap();
}

fn export(source: &Path, target: &Path, maximizer: serde_json::Value) -> Vec<[f32; 2]> {
    let mix: Mix = serde_json::from_value(serde_json::json!({
        "tracks": [Track::new("vocals")], "master_db": 0.0, "first": 0, "end": FRAMES, "looping": false,
        "master_maximizer": maximizer,
    }))
    .unwrap();
    assert!(mix.master_maximizer.valid());
    let render = Render {
        tracks: &[RenderTrack {
            path: source,
            controls: Some(&mix.tracks[0]),
        }],
        frames: FRAMES,
        first: 0,
        end: FRAMES,
        prefix: 0,
        mix: &mix,
        master: true,
        format: WaveFormat::Float32,
    };
    render
        .write(target, &CancellationToken::new(), |_| {})
        .unwrap();
    let mut wave = StereoWave::open(target, FRAMES).unwrap();
    let mut bytes = vec![0; FRAMES as usize * 8];
    wave.seek(0).unwrap();
    wave.read(&mut bytes).unwrap();
    bytes
        .as_chunks::<8>()
        .0
        .iter()
        .map(|pair| {
            [
                sample_value(&pair[..4]).unwrap(),
                sample_value(&pair[4..]).unwrap(),
            ]
        })
        .collect()
}

#[test]
fn the_export_matches_the_realtime_maximizer_and_keeps_length_and_ceiling() {
    let references: Vec<Reference> = serde_json::from_str(include_str!(
        "../../../../frontend/react/stems/mixer-maximizer-parity.json"
    ))
    .unwrap();
    let folder = tempfile::tempdir().unwrap();
    let (source, target) = (
        folder.path().join("music.wav"),
        folder.path().join("mix.wav"),
    );
    write_music(&source);
    for reference in references {
        let settings = serde_json::json!({ "mode": reference.mode, "gain_db": 6.0 });
        let chain = serde_json::from_value::<MaximizerSettings>(settings.clone())
            .unwrap()
            .chain(f64::from(RATE));
        assert_eq!(chain.latency(), reference.latency, "{}", reference.mode);
        let mix = export(&source, &target, settings);
        for (frame, expected) in reference.samples {
            for (sample, expected) in mix[frame as usize].iter().zip(expected) {
                assert!(
                    (sample - expected).abs() < 1e-5,
                    "{}, frame {frame}: {sample} instead of {expected}",
                    reference.mode
                );
            }
        }
        let peak = mix
            .iter()
            .flatten()
            .fold(0.0_f32, |peak, sample| peak.max(sample.abs()));
        assert!((0.8..0.891).contains(&peak), "{}: {peak}", reference.mode);
    }
}

#[test]
fn a_maximizer_that_is_off_leaves_the_mix_alone() {
    let folder = tempfile::tempdir().unwrap();
    let (source, target) = (
        folder.path().join("music.wav"),
        folder.path().join("mix.wav"),
    );
    write_music(&source);
    let without = export(&source, &target, serde_json::json!({}));
    let off = export(
        &source,
        &target,
        serde_json::json!({ "mode": "off", "gain_db": 6.0 }),
    );
    assert_eq!(without, off);
}

/// The highest value between the frames of a file, with a filter longer than the one of the limiter.
fn true_peak(path: &Path) -> f64 {
    const REACH: usize = 256;
    const STEPS: usize = 8;
    let mut file = File::open(path).unwrap();
    let (_, start) = crate::audio_facts::float_data(&mut file).unwrap();
    let bytes = std::fs::read(path).unwrap();
    let left: Vec<f64> = bytes[start as usize..]
        .as_chunks::<8>()
        .0
        .iter()
        .map(|pair| f64::from(sample_value(&pair[..4]).unwrap()))
        .collect();
    let mut peak = 0.0_f64;
    for step in 0..STEPS {
        let taps: Vec<f64> = (0..2 * REACH)
            .map(|tap| {
                let distance = tap as f64 + 1.0 - REACH as f64 - step as f64 / STEPS as f64;
                let angle = std::f64::consts::PI * distance;
                let sinc = if angle == 0.0 {
                    1.0
                } else {
                    angle.sin() / angle
                };
                sinc * (angle / (2 * REACH) as f64).cos().powi(2)
            })
            .collect();
        for window in left.windows(2 * REACH) {
            let value: f64 = window.iter().zip(&taps).map(|(a, b)| a * b).sum();
            peak = peak.max(value.abs());
        }
    }
    20.0 * peak.log10()
}

/// A tone whose overtone lowers its peaks. The conversion to another rate removes this overtone.
fn write_flattened_tone(target: &Path) {
    let mut audio = Vec::new();
    header(&mut audio, WaveFormat::Float32, FRAMES, RATE, 2).unwrap();
    for frame in 0..FRAMES {
        let angle = TAU * 7_200.0 * frame as f64 / f64::from(RATE);
        let sample = 0.6 * angle.sin() + 0.1 * (3.0 * angle).sin();
        for _ in 0..2 {
            audio.extend((sample as f32).to_le_bytes());
        }
    }
    std::fs::write(target, &audio).unwrap();
}

#[test]
fn another_sample_rate_keeps_the_ceiling() {
    let folder = tempfile::tempdir().unwrap();
    let (source, target) = (
        folder.path().join("tone.wav"),
        folder.path().join("mix.wav"),
    );
    write_flattened_tone(&source);
    for mode in ["adaptive", "clip", "bands"] {
        let mix: Mix = serde_json::from_value(serde_json::json!({
            "tracks": [Track::new("vocals")], "master_db": 0.0, "first": 0, "end": FRAMES, "looping": false,
            "master_maximizer": { "mode": mode, "gain_db": 9.0 },
        }))
        .unwrap();
        let render = Render {
            tracks: &[RenderTrack {
                path: &source,
                controls: Some(&mix.tracks[0]),
            }],
            frames: FRAMES,
            first: 0,
            end: FRAMES,
            prefix: 0,
            mix: &mix,
            master: true,
            format: WaveFormat::Float32,
        };
        let peaks = [RATE, 48_000].map(|rate| {
            let cancel = CancellationToken::new();
            let mut done = Vec::new();
            render
                .write_as(&target, rate, 2, &cancel, |frames| done.push(frames))
                .unwrap();
            assert!(done.is_sorted() && done.last() == Some(&FRAMES), "{done:?}");
            if rate != RATE {
                let converted = done.iter().filter(|frames| **frames > FRAMES / 2).count() as u64;
                let blocks = crate::stems::resample::aligned_frames(FRAMES, rate).div_ceil(4096);
                assert_eq!(converted, blocks, "{done:?}");
            }
            let facts = crate::audio_facts::wav_facts(&std::fs::read(&target).unwrap()).unwrap();
            let frames = crate::stems::resample::aligned_frames(FRAMES, rate);
            assert_eq!((facts.sample_rate_hz, facts.frames), (rate, frames));
            true_peak(&target)
        });
        for peak in peaks {
            assert!((-1.8..-1.0).contains(&peak), "{mode}: {peaks:?}");
        }
    }
}

#[test]
fn settings_return_as_they_were_saved() {
    let mix = |maximizer: serde_json::Value| -> Mix {
        serde_json::from_value(serde_json::json!({
            "tracks": [], "master_db": 0.0, "first": 0, "end": FRAMES, "looping": false,
            "master_maximizer": maximizer,
        }))
        .unwrap()
    };
    for saved in [
        serde_json::json!({ "mode": "off", "gain_db": 0.0 }),
        serde_json::json!({ "mode": "adaptive", "gain_db": 0.0 }),
        serde_json::json!({ "mode": "clip", "gain_db": 3.0 }),
    ] {
        let returned = serde_json::to_value(mix(saved.clone())).unwrap();
        assert_eq!(returned["master_maximizer"], saved);
    }
    let untouched = serde_json::to_value(mix(serde_json::json!({ "mode": "off", "gain_db": 3.0 })));
    assert!(untouched.unwrap().get("master_maximizer").is_none());
    let without_gain = mix(serde_json::json!({ "mode": "adaptive" }));
    assert_eq!(without_gain.master_maximizer.gain_db, 0.0);
}

#[test]
fn a_rate_conversion_clips_at_the_limiter_only_without_a_maximizer_behind_it() {
    for (mode, clips) in [("off", true), ("adaptive", false)] {
        let mix: Mix = serde_json::from_value(serde_json::json!({
            "tracks": [], "master_db": 0.0, "first": 0, "end": FRAMES, "looping": false,
            "master_dynamics": { "brickwall": true, "threshold_db": -6.0 },
            "master_maximizer": { "mode": mode, "gain_db": 4.0 },
        }))
        .unwrap();
        let render = Render {
            tracks: &[],
            frames: FRAMES,
            first: 0,
            end: FRAMES,
            prefix: 0,
            mix: &mix,
            master: true,
            format: WaveFormat::Float32,
        };
        assert_eq!(render.clip_ceiling().is_some(), clips, "{mode}");
    }
}
