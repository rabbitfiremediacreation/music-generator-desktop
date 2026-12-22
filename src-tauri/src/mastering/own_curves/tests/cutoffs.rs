//! Where a song ends, for many kinds of recordings.
use super::{signals::*, *};
use crate::mastering::curve::edges;

/// Below 10 kHz a steep fall counts as music, so there only the bands wholly beyond it are missing.
#[test]
fn a_cutoff_is_found_at_every_level_and_in_every_format() {
    let folder = tempfile::tempdir().unwrap();
    let profile = dark(folder.path());
    let path = folder.path().join("reference.wav");
    for cutoff in [5_000.0, 7_000.0, 9_000.0, 11_000.0, 13_000.0, 16_000.0] {
        let bright = cut(&white(), cutoff, SHARP);
        for samples in [darkened(&bright, 0.5), bright] {
            for storage in STORAGES {
                for amplitude in AMPLITUDES {
                    store(&path, &samples, amplitude, storage);
                    let levels = curve(&path, &work()).unwrap();
                    let case = format!("{cutoff} {storage:?} {amplitude}");
                    for (center, level) in levels.bands() {
                        let (start, end) = edges(center);
                        let reached = if cutoff < 10_000.0 { start } else { end };
                        assert!(
                            level.is_none() || reached < 1.03 * cutoff,
                            "{case} {center}"
                        );
                        assert!(level.is_some() || end > 0.97 * cutoff, "{case} {center}");
                    }
                    for preset in [Preset::Balanced, Preset::Warm, Preset::Clear] {
                        assert_eq!(highs(&profile, levels, preset), [0.0; 2], "{case}");
                    }
                }
            }
        }
    }
}

#[test]
fn songs_that_reach_17_kilohertz_count_as_complete() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("reference.wav");
    for (cutoff, complete) in [(16_800.0, false), (17_200.0, true), (19_000.0, true)] {
        let samples = cut(&white(), cutoff, SHARP);
        for storage in STORAGES {
            for amplitude in AMPLITUDES {
                store(&path, &samples, amplitude, storage);
                let levels = levels(&curve(&path, &work()).unwrap());
                let highest = levels[BANDS - 1].is_some();
                assert_eq!(highest, complete, "{cutoff} {storage:?} {amplitude}");
            }
        }
    }
}

/// Only a very quiet song may lose the highs that lie close to the noise of 16 bits.
#[test]
fn dark_songs_with_all_highs_are_not_cut_off() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("reference.wav");
    let bright = {
        write(&path, RATE, 3, 0.1, 0.0);
        measure(&path, &work()).unwrap()
    };
    let white = white();
    for dull in [0.0, 0.5, 0.8, 0.95] {
        let samples = darkened(&white, dull);
        for storage in STORAGES {
            for amplitude in AMPLITUDES {
                store(&path, &samples, amplitude, storage);
                let case = format!("{dull} {storage:?} {amplitude}");
                let levels = curve(&path, &work()).unwrap();
                let complete = levels.bands().all(|(_, level)| level.is_some());
                let quiet = amplitude < 0.01 || (dull > 0.9 && amplitude < 0.1);
                assert!(complete || quiet, "{case}");
                assert_eq!(
                    measure(&path, &work()).unwrap().top,
                    f64::from(RATE) / 2.0,
                    "{case}"
                );
                if complete && dull > 0.5 {
                    let gains = highs(&bright, levels, Preset::Balanced);
                    assert!(gains[0] < -1.0, "{case} {gains:?}");
                }
            }
        }
    }
}

/// `samples` with eight hits of a hi-hat around 10 kHz per second.
fn with_hats(samples: &[f64]) -> Vec<f64> {
    let mut seed = 21;
    let hiss: Vec<f64> = samples.iter().map(|_| noise(&mut seed)).collect();
    let low = cut(&hiss, 9_000.0, SLOPED);
    let high = cut(&hiss, 11_000.0, SLOPED);
    let band = high.iter().zip(low).map(|(high, low)| high - low);
    samples
        .iter()
        .zip(band.enumerate())
        .map(|(sample, (frame, hat))| {
            let since = frame % (RATE as usize / 8);
            sample + 3.0 * hat * (-(since as f64) / 1_000.0).exp()
        })
        .collect()
}

/// `samples` with the harmonics of a chord up to 5 kHz.
fn with_chord(samples: &[f64]) -> Vec<f64> {
    [220.0, 277.2, 329.6]
        .iter()
        .fold(samples.to_vec(), |mixed, root| {
            (1..=15).map(f64::from).fold(mixed, |mixed, harmonic| {
                with_tone(&mixed, root * harmonic, 0.5 / harmonic)
            })
        })
}

/// Every kind of music keeps its highs when it is complete and loses them when it is cut off.
#[test]
fn realistic_references_end_where_they_were_cut_off() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("reference.wav");
    let (white, pink) = (white(), pink(&white()));
    let materials = [
        ("white", white.clone()),
        ("pink", pink.clone()),
        ("dark", darkened(&white, 0.7)),
        ("tone at 880 Hz", with_tone(&pink, 880.0, 1.0)),
        ("tone at 6 kHz", with_tone(&pink, 6_000.0, 1.0)),
        ("hats", with_hats(&pink)),
        ("chord", with_chord(&pink)),
    ];
    let ends = [
        (None, true),
        (Some(11_000.0), false),
        (Some(16_000.0), false),
        (Some(17_200.0), true),
        (Some(19_000.0), true),
    ];
    for (material, samples) in materials {
        for (end, complete) in ends {
            for (slope, half) in [("sharp", SHARP), ("sloped", SLOPED)] {
                let song = end.map_or(samples.clone(), |end| cut(&samples, end, half));
                for (storage, gain) in [
                    (Storage::Float, 0.3),
                    (Storage::Pcm16, 0.3),
                    (Storage::Dithered, 0.3),
                    (Storage::Dithered, 0.05),
                ] {
                    store(&path, &song, gain, storage);
                    let highest = levels(&curve(&path, &work()).unwrap())[BANDS - 1];
                    assert_eq!(
                        highest.is_some(),
                        complete,
                        "{material}, {slope} end at {end:?}, {storage:?} at {gain}"
                    );
                }
            }
        }
    }
}

#[test]
fn one_song_that_ends_early_decides_for_the_mean() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("reference.wav");
    let measured = |samples: &[f64]| {
        store(&path, samples, 0.3, Storage::Pcm16);
        curve(&path, &work()).unwrap()
    };
    let white = white();
    let full = [
        measured(&white),
        measured(&pink(&white)),
        measured(&darkened(&white, 0.7)),
    ];
    let short = measured(&cut(&white, 16_000.0, SLOPED));
    let highest = |curves: &[Curve]| levels(&Curve::mean(curves))[BANDS - 1];
    assert!(highest(&full).is_some());
    assert!(highest(&[full[0], full[1], full[2], short]).is_none());
}

/// However much noise covers the edge, a song that is cut off never asks for more highs than the
/// complete song in the same file would, because the cutoff only took something away.
#[test]
fn a_cutoff_in_noise_asks_for_no_more_than_the_complete_song() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("reference.wav");
    store(&path, &darkened(&white(), 0.95), 0.3, Storage::Float);
    let song = measure(&path, &work()).unwrap();
    for dull in [0.5, 0.7, 0.8, 0.9] {
        let samples = darkened(&white(), dull);
        for gain in [0.3, 0.03, 0.01, 0.003] {
            for end in [9_000.0, 12_000.0, 16_000.0] {
                let boost = |samples: &[f64]| {
                    store(&path, samples, gain, Storage::Dithered);
                    let levels = curve(&path, &work()).unwrap();
                    let gains = highs(&song, levels, Preset::Balanced);
                    [12_000.0, 16_000.0].map(|at| filtered([0.0, 0.0, gains[0], gains[1]], at))
                };
                let (short, full) = (boost(&cut(&samples, end, SHARP)), boost(&samples));
                for (short, full) in short.into_iter().zip(full) {
                    assert!(
                        short < full.max(0.0) + 0.3,
                        "{dull} {gain} {end}: {short} instead of {full}"
                    );
                }
            }
        }
    }
}

/// Whatever a curve asks for, each filter stays within the preset plus the reach of the strength,
/// the limits that also hold for every style.
#[test]
fn no_curve_takes_the_highs_beyond_the_limits_of_a_style() {
    let folder = tempfile::tempdir().unwrap();
    let song = dark(folder.path());
    for far in [-60.0, -10.0, 10.0, 60.0] {
        let levels = Curve::from_fn(|at| Some(if at > 2_600.0 { far } else { 0.0 }));
        for amount in [0, 50, 100] {
            let options = Options {
                style_amount: Amount(amount),
                ..towards(levels)
            };
            let [_, _, presence, air] =
                balance(&song, Preset::Balanced, &options.goal(&song.spectrum));
            let reach = 3.0 * f64::from(amount) / 100.0;
            assert!(
                (-reach..=3.0 + reach).contains(&presence),
                "{far} {amount}: {presence}"
            );
            assert!(
                (-reach..=2.0 + reach).contains(&air),
                "{far} {amount}: {air}"
            );
        }
    }
}

/// Songs in this repository after common codecs. Prints where they end and what an end that noise
/// hides would cost: the boost at 12 and 16 kHz, next to the complete song and the neutral style.
#[test]
#[ignore = "needs ffmpeg with libmp3lame"]
fn real_codecs() {
    let folder = tempfile::tempdir().unwrap();
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/site/src/assets");
    let run = |input: &Path, args: &[&str], output: &str| -> PathBuf {
        let output = folder.path().join(output);
        let done = std::process::Command::new("ffmpeg")
            .args(["-nostdin", "-v", "error", "-y", "-i"])
            .arg(input)
            .args(args)
            .arg(&output)
            .status()
            .unwrap();
        assert!(done.success());
        output
    };
    let wav = ["-c:a", "pcm_s16le"];
    let song = run(&assets.join("mastering/de-original.m4a"), &wav, "song.wav");
    let song = measure(&song, &work()).unwrap();
    let boost = |options: Options| {
        let [_, _, presence, air] = balance(&song, options.preset, &options.goal(&song.spectrum));
        [12_000.0, 16_000.0].map(|at| filtered([0.0, 0.0, presence, air], at))
    };
    let [low, high] = boost(Options {
        style: Some(Style::Neutral),
        ..Options::default()
    });
    println!("neutral: {low:+.2} {high:+.2} dB");
    let quiet = |by: u32| format!("volume=-{by}dB,aresample=osf=s16:dither_method=triangular");
    let quieter = [quiet(24), quiet(48)];
    for name in [
        "mastering/en-original",
        "songs/neon-rain",
        "songs/swiss-posse",
        "studio/drums",
        "studio/keys",
        "studio/bass",
        "studio/guitar",
        "studio/vocal",
    ] {
        let source = run(&assets.join(format!("{name}.m4a")), &wav, "source.wav");
        let mut versions = vec![("source", source.clone())];
        for rate in ["96k", "128k", "160k", "192k", "320k"] {
            let mp3 = run(&source, &["-c:a", "libmp3lame", "-b:a", rate], "coded.mp3");
            versions.push((rate, run(&mp3, &wav, &format!("{rate}.wav"))));
            for (label, filter) in ["  -24 dB", "  -48 dB"].into_iter().zip(&quieter) {
                let output = format!("{rate}{}.wav", label.trim());
                versions.push((label, run(&mp3, &["-af", filter], &output)));
            }
        }
        let aac = run(&source, &["-c:a", "aac", "-b:a", "96k"], "coded.m4a");
        versions.push(("aac 96k", run(&aac, &wav, "aac.wav")));
        let small = run(&source, &["-ar", "32000", "-c:a", "pcm_s16le"], "small.wav");
        let again = ["-ar", "48000", "-c:a", "pcm_s16le"];
        versions.push(("32 kHz", small.clone()));
        versions.push(("upsampled", run(&small, &again, "upsampled.wav")));
        let output = run(&source, &["-af", &quieter[1]], "source-quiet.wav");
        versions.push(("source -48 dB", output));
        for (version, path) in versions {
            let Profile { top, clearance, .. } = measure(&path, &work()).unwrap();
            let clearance = levels(&clearance)[BANDS - 1].unwrap_or(f64::NEG_INFINITY);
            let Ok(levels) = curve(&path, &work()) else {
                println!("{name}\t{version}\tonly noise");
                continue;
            };
            if version == "source" && !name.starts_with("studio/") {
                assert!(clearance > 40.0, "{name} {clearance}");
            }
            let [[a, b], [c, d]] = [50, 100].map(|amount| {
                boost(Options {
                    style_amount: Amount(amount),
                    ..towards(levels)
                })
            });
            if ["96k", "128k", "aac 96k", "32 kHz", "upsampled"].contains(&version) {
                assert_eq!([a, b, c, d], [0.0; 4], "{name} {version} ends at {top}");
            }
            if ["studio/keys", "studio/bass", "studio/guitar"].contains(&name) {
                let boost = a.max(b).max(c).max(d);
                assert!(boost <= 0.0, "{name} {version} asks for {boost} dB");
            }
            println!(
                "{name}\t{version}\t{top:.0} Hz\t50 %: {a:+.2} {b:+.2}\t100 %: {c:+.2} {d:+.2} dB\t{clearance:.0} dB above noise"
            );
        }
    }
}
