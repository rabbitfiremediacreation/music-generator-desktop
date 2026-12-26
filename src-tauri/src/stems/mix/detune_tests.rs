use super::*;
use std::{collections::BTreeMap, f64::consts::TAU};

const FRAMES: u64 = 2 * RATE as u64;

/// Two different notes on the two sides. The live test builds the same signal.
fn write_voice(path: &Path) {
    let tone = |hz: f64, frame: u64| (TAU * hz * (frame as f64 / f64::from(RATE))).sin();
    let mut audio = Vec::new();
    header(&mut audio, WaveFormat::Float32, FRAMES, RATE, 2).unwrap();
    for frame in 0..FRAMES {
        let left = 0.4 * tone(220.0, frame) + 0.2 * tone(660.0, frame);
        let right = 0.3 * tone(330.0, frame) + 0.1 * tone(1980.0, frame);
        audio.extend((left as f32).to_le_bytes());
        audio.extend((right as f32).to_le_bytes());
    }
    std::fs::write(path, audio).unwrap();
}

/// Export the range as a processed track, or as a raw one without controls.
fn export(source: &Path, track: Option<&Track>, first: u64, end: u64) -> Vec<u8> {
    let output = source.with_file_name("output.wav");
    let mix: Mix = serde_json::from_value(serde_json::json!({
        "tracks": [], "master_db": 0, "first": first, "end": end, "looping": false
    }))
    .unwrap();
    Render {
        tracks: &[RenderTrack {
            path: source,
            controls: track,
        }],
        frames: FRAMES,
        first,
        end,
        prefix: 0,
        mix: &mix,
        master: false,
        format: WaveFormat::Float32,
    }
    .write(&output, &CancellationToken::new(), |_| {})
    .unwrap();
    std::fs::read(output).unwrap()
}

fn detuned(cents: f64) -> Track {
    Track {
        detune_cents: cents,
        ..Track::new("vocals")
    }
}

#[test]
fn detuned_export_matches_the_live_output_and_keeps_length_and_source() {
    #[derive(Deserialize)]
    struct Reference {
        detune_cents: f64,
        samples: BTreeMap<usize, [f32; 2]>,
    }
    let reference: Reference = serde_json::from_str(include_str!(
        "../../../../frontend/react/stems/mixer-detune-parity.json"
    ))
    .unwrap();
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("voice.wav");
    write_voice(&source);
    let dry = std::fs::read(&source).unwrap();

    let output = export(&source, Some(&detuned(reference.detune_cents)), 0, FRAMES);
    assert_eq!(output.len(), dry.len());
    let samples = &output[output.len() - FRAMES as usize * 8..];
    for (frame, expected) in reference.samples {
        for (side, expected) in expected.into_iter().enumerate() {
            let start = frame * 8 + side * 4;
            let actual = sample_value(&samples[start..start + 4]).unwrap();
            assert!(
                (actual - expected).abs() < 1e-6,
                "frame {frame}, side {side}: {actual} != {expected}"
            );
        }
    }
    assert_eq!(std::fs::read(&source).unwrap(), dry);
}

#[test]
fn neutral_and_raw_exports_are_bit_exact() {
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("voice.wav");
    write_voice(&source);
    let dry = std::fs::read(&source).unwrap();
    assert_eq!(export(&source, Some(&detuned(0.0)), 0, FRAMES), dry);
    assert_eq!(export(&source, None, 0, FRAMES), dry);
}

#[test]
fn a_trimmed_export_starts_on_the_exact_source_frame() {
    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("voice.wav");
    write_voice(&source);
    let first = 30_000;
    let dry = export(&source, None, first, FRAMES);
    let output = export(&source, Some(&detuned(100.0)), first, FRAMES);
    assert_eq!(output.len(), dry.len());
    let start = dry.len() - (FRAMES - first) as usize * 8;
    let [actual, expected] =
        [&output, &dry].map(|wave| sample_value(&wave[start..start + 4]).unwrap());
    assert!((actual - expected).abs() < 1e-6);
}

#[test]
fn detune_is_limited_to_vocal_tracks_and_only_stored_when_set() {
    for cents in [-100.0, 100.0] {
        assert!(detuned(cents).valid(1.0));
        assert!(!detuned(cents * 1.01).valid(1.0));
    }
    assert!(!detuned(f64::NAN).valid(1.0));
    for (role, valid) in [("lead-vocal", true), ("back-vocal", true), ("drums", false)] {
        let track = Track {
            detune_cents: 20.0,
            ..Track::new(role)
        };
        assert_eq!(track.valid(1.0), valid, "{role}");
    }

    let legacy = serde_json::to_value(Track::new("vocals")).unwrap();
    assert!(legacy.get("detune_cents").is_none());
    let loaded: Track = serde_json::from_value(legacy.clone()).unwrap();
    assert_eq!(loaded.detune_cents, 0.0);
    assert_eq!(serde_json::to_value(loaded).unwrap(), legacy);
    let stored = serde_json::to_value(detuned(-20.0)).unwrap();
    let loaded: Track = serde_json::from_value(stored).unwrap();
    assert_eq!(loaded.detune_cents, -20.0);
}
