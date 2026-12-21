//! Listening material from real separated songs. Each folder in `MUSIC_MASTER_TRACKS_QA` holds
//! `original.wav` and the four tracks. The passages land in `MUSIC_MASTER_TRACKS_OUT`.
use super::{
    audio::{Sink, Source},
    bleed::changes,
    makeup::makeup,
    preview,
    proposal::{propose, Aim, TrackTarget},
    render::measure,
    track_plan::{compressor, silent, tone, Role, ROLES},
    work::Work,
    Band, Compressor, Equalizer, Options, Preset, TrackSettings, Treatment,
};
use crate::{signal::biquad::amplitude, stems::wave::WaveFormat};
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

const PRESETS: [Preset; 4] = [
    Preset::Balanced,
    Preset::Punchy,
    Preset::Warm,
    Preset::Clear,
];

fn folder(variable: &str) -> PathBuf {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("{variable} is missing"))
}

fn songs() -> Vec<PathBuf> {
    let mut songs: Vec<_> = std::fs::read_dir(folder("MUSIC_MASTER_TRACKS_QA"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.join("original.wav").is_file())
        .collect();
    songs.sort();
    songs
}

/// Write the original and the treated passage of `song` as `<song>-A-original.wav` and
/// `<song>-<label>.wav`, at the same loudness.
fn listen(song: &Path, label: &str, options: Options) {
    let work = tempfile::tempdir().unwrap();
    let bytes = preview::render(
        &song.join("original.wav"),
        song,
        work.path(),
        options,
        &Work::new(CancellationToken::new()),
    )
    .unwrap();
    let rate = u32::from_le_bytes(bytes[..4].try_into().unwrap());
    let samples: Vec<f64> = bytes[4..]
        .as_chunks::<4>()
        .0
        .iter()
        .map(|sample| f64::from(f32::from_le_bytes(*sample)))
        .collect();
    let name = song.file_name().unwrap().to_string_lossy();
    let out = folder("MUSIC_MASTER_TRACKS_OUT");
    for (side, file) in [(0, "A-original"), (2, label)] {
        let frames: Vec<[f64; 2]> = samples
            .as_chunks::<4>()
            .0
            .iter()
            .map(|frame| [frame[side], frame[side + 1]])
            .collect();
        let path = out.join(format!("{name}-{file}.wav"));
        let mut sink =
            Sink::create(&path, WaveFormat::Pcm24, frames.len() as u64, rate, 2).unwrap();
        sink.write(&frames).unwrap();
        sink.finish().unwrap();
    }
}

/// The same change for every track: `boost` on the band that suits it and a compressor that
/// starts at `threshold` above the loudness with `ratio`.
fn everywhere(boost: f64, threshold: f64, ratio: f64) -> Treatment {
    let settings = |role: Role| {
        let target = Preset::Balanced.track(role);
        varied(&target, |settings| {
            match role {
                Role::Vocals => {
                    settings.equalizer.mid.gain = boost;
                    settings.equalizer.high.gain = boost;
                }
                Role::Drums | Role::Bass => settings.equalizer.low.gain = boost,
                Role::Other => settings.equalizer.mid.gain = boost,
            }
            settings.compressor.threshold = threshold;
            settings.compressor.ratio = ratio;
        })
    };
    Treatment {
        vocals: Some(settings(Role::Vocals)),
        drums: Some(settings(Role::Drums)),
        bass: Some(settings(Role::Bass)),
        other: Some(settings(Role::Other)),
    }
}

/// Passages for a listening test: B with the treatment before proposals comes from main.
#[test]
#[ignore = "needs real separated songs"]
fn passages_for_listening() {
    let options = Options {
        tracks: true,
        ..Options::default()
    };
    for song in songs() {
        listen(&song, "C-proposal", options);
        let treatment = everywhere(9.0, -6.0, 8.0);
        listen(
            &song,
            "D-exaggerated",
            Options {
                treatment,
                ..options
            },
        );
        let (_, highest) = Band::GAIN;
        let treatment = everywhere(highest, Compressor::THRESHOLD.0, Compressor::RATIO.1);
        assert!(treatment.valid());
        listen(
            &song,
            "E-limits",
            Options {
                treatment,
                ..options
            },
        );
    }
}

/// Settings for the measurement: neutral, with one change.
fn varied(target: &TrackTarget, change: impl FnOnce(&mut TrackSettings)) -> TrackSettings {
    let band = |aim: Aim| Band {
        frequency: aim.frequency,
        gain: 0.0,
    };
    let mut settings = TrackSettings {
        compressor: Compressor {
            threshold: 20.0,
            ratio: 1.0,
            attack_ms: target.attack_ms,
            release_ms: target.release_ms,
        },
        equalizer: Equalizer {
            low: band(target.low),
            mid: band(target.mid),
            high: band(target.high),
        },
    };
    change(&mut settings);
    settings
}

/// Prints how much each treatment of each track changes the sound of the other tracks.
#[test]
#[ignore = "needs real separated songs"]
fn treatments_change_the_other_tracks() {
    let work = Work::new(CancellationToken::new());
    println!("song\ttrack\ttreatment\tforeign_db\town_db\tmakeup_db");
    for song in songs() {
        let name = song.file_name().unwrap().to_string_lossy().into_owned();
        for role in ROLES {
            let file = role.file(&song);
            let profile = measure(&file, &work).unwrap();
            if silent(&profile) {
                continue;
            }
            let target = Preset::Balanced.track(role);
            let crest = profile.usual_peak - profile.loudness.unwrap();
            let mut cases: Vec<(String, TrackSettings)> = PRESETS
                .iter()
                .map(|preset| {
                    (
                        format!("proposal-{preset:?}"),
                        propose(&profile, &preset.track(role)),
                    )
                })
                .collect();
            for gain in [-12.0, -6.0, -3.0, 3.0, 4.5, 6.0, 9.0, 12.0] {
                cases.push((
                    format!("low{gain:+}"),
                    varied(&target, |s| s.equalizer.low.gain = gain),
                ));
                cases.push((
                    format!("mid{gain:+}"),
                    varied(&target, |s| s.equalizer.mid.gain = gain),
                ));
                cases.push((
                    format!("high{gain:+}"),
                    varied(&target, |s| s.equalizer.high.gain = gain),
                ));
            }
            for (threshold, ratio) in [
                (crest - 6.0, 2.0),
                (crest - 6.0, 4.0),
                (crest - 10.0, 4.0),
                (0.0, 2.0),
                (0.0, 4.0),
                (0.0, 8.0),
                (-6.0, 4.0),
            ] {
                let threshold = threshold.round();
                cases.push((
                    format!("comp{threshold:+}/{ratio}"),
                    varied(&target, |s| {
                        s.compressor.threshold = threshold;
                        s.compressor.ratio = ratio;
                    }),
                ));
            }
            let rate = f64::from(Source::open(&file).unwrap().rate);
            let makeups: Vec<f64> = cases
                .iter()
                .map(|(_, settings)| {
                    if settings.compressor.active() {
                        makeup(&file, &profile, settings, &work).unwrap()
                    } else {
                        0.0
                    }
                })
                .collect();
            let treatments = cases
                .iter()
                .zip(&makeups)
                .map(|((_, settings), makeup)| {
                    let mut stages = tone(settings, rate);
                    stages.extend(compressor(&profile, settings, *makeup, rate));
                    stages
                })
                .collect();
            let (changes, raw) = changes(&song, role, treatments, &work);
            let name = &name;
            let track = role.name();
            for (gain, label) in [(3.0, "mix+3"), (-3.0, "mix-3")] {
                let factor = 20.0 * (amplitude(gain) - 1.0_f64).abs().log10();
                println!(
                    "{name}\t{track}\t{label}\t{:.1}\t{:.1}\t0",
                    raw.foreign + factor,
                    raw.own + factor
                );
            }
            for (((label, _), change), makeup) in cases.iter().zip(changes).zip(makeups) {
                println!(
                    "{name}\t{track}\t{label}\t{:.1}\t{:.1}\t{makeup:.1}",
                    change.foreign, change.own
                );
            }
            println!(
                "{name}\t{track}\tcrest\t{crest:.1}\t{:.1}\t{:.1}",
                profile.warmth, profile.presence
            );
        }
    }
}

/// Prints what the proposals start from: crest and tone of every track.
#[test]
#[ignore = "needs real separated songs"]
fn profiles_of_real_tracks() {
    let work = Work::new(CancellationToken::new());
    println!("song\ttrack\tloudness\tcrest\tbass\twarmth\tpresence\tair\tside");
    for song in songs() {
        let name = song.file_name().unwrap().to_string_lossy().into_owned();
        for role in ROLES {
            let profile = measure(&role.file(&song), &work).unwrap();
            let Some(loudness) = profile.loudness else {
                continue;
            };
            let crest = profile.usual_peak - loudness;
            let tone = [
                profile.bass,
                profile.warmth,
                profile.presence,
                profile.air,
                profile.side,
            ];
            let tone = tone.map(|value| format!("{value:.1}")).join("\t");
            println!("{name}\t{}\t{loudness:.1}\t{crest:.1}\t{tone}", role.name());
        }
    }
}
