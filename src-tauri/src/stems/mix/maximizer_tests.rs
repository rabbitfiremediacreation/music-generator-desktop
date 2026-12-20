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
