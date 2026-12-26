//! Whole masters of the songs of `mastering/listening.rs` with transient shaping, cut to their
//! loudest passage for a listening test, and what they do to the hits and the peaks.
use super::{Shaper, Transients};
use crate::{
    mastering::{
        audio::{Block, Source},
        bleed::changes,
        excerpt,
        listening::songs,
        render::{measure, render},
        track_plan::{silent, Role},
        track_tests::{neutral, only},
        work::Work,
        LoudnessTarget, Maximizer, Options, Preset, TrackSettings,
    },
    signal::biquad::amplitude,
};
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

const WINDOW_MS: f64 = 10.0;
/// A window this far above the mean of the windows before it starts a hit.
const HIT_DB: f64 = 6.0;

fn out() -> PathBuf {
    PathBuf::from(std::env::var_os("MUSIC_MASTER_TRACKS_OUT").expect("MUSIC_MASTER_TRACKS_OUT"))
}

fn punchy(loudness: LoudnessTarget, maximizer: Maximizer) -> Options {
    Options {
        preset: Preset::Punchy,
        tracks: true,
        loudness,
        maximizer,
        ..Options::default()
    }
}

/// Drums with the strongest attack the control allows.
fn harder() -> TrackSettings {
    TrackSettings {
        transients: Transients {
            attack: Transients::LIMITS.1,
            sustain: 0.0,
        },
        ..neutral()
    }
}

/// The variants of the listening test, and whether they are written for it or only measured. `B`,
/// the same masters without transient shaping, comes from a build of main. `D` keeps the proposal
/// for every other track, only the drums get the strongest attack with neutral compressor and EQ.
fn variants() -> Vec<(&'static str, Options, bool)> {
    let harder = Options {
        treatment: only(Role::Drums, harder()),
        ..punchy(LoudnessTarget::Preset, Maximizer::Off)
    };
    vec![
        (
            "C-transients",
            punchy(LoudnessTarget::Preset, Maximizer::Off),
            true,
        ),
        ("D-drums-attack", harder, true),
        (
            "loud-adaptive",
            punchy(LoudnessTarget::Loud, Maximizer::Adaptive),
            false,
        ),
        (
            "loud-clip",
            punchy(LoudnessTarget::Loud, Maximizer::Clip),
            false,
        ),
        (
            "loud-bands-harder",
            Options {
                loudness: LoudnessTarget::Loud,
                maximizer: Maximizer::Bands,
                ..harder
            },
            false,
        ),
    ]
}

/// Peak and power of every window of `WINDOW_MS`, in decibels.
fn windows(block: &Block, rate: u32) -> Vec<(f64, f64)> {
    let size = (f64::from(rate) * WINDOW_MS / 1000.0) as usize;
    block
        .chunks_exact(size)
        .map(|frames| {
            let peak = frames
                .iter()
                .flatten()
                .fold(0.0_f64, |peak, sample| peak.max(sample.abs()));
            let power = frames
                .iter()
                .flatten()
                .map(|sample| sample * sample)
                .sum::<f64>()
                / (2 * size) as f64;
            (
                20.0 * peak.max(1e-10).log10(),
                10.0 * power.max(1e-20).log10(),
            )
        })
        .collect()
}

/// The windows of `original` where a hit begins.
fn hits(original: &[(f64, f64)]) -> Vec<usize> {
    (5..original.len().saturating_sub(20))
        .filter(|&index| {
            let before = original[index - 5..index]
                .iter()
                .map(|(_, power)| power)
                .sum::<f64>()
                / 5.0;
            original[index].1 > before + HIT_DB && original[index - 1].1 <= before + HIT_DB
        })
        .collect()
}

/// Mean decibels by which the peak of a hit lies above the power 100 to 200 ms later.
fn contrast(windows: &[(f64, f64)], hits: &[usize]) -> f64 {
    let each = hits.iter().map(|&hit| {
        let tail = windows[hit + 10..hit + 20]
            .iter()
            .map(|(_, power)| power)
            .sum::<f64>()
            / 10.0;
        windows[hit].0 - tail
    });
    each.sum::<f64>() / hits.len().max(1) as f64
}

fn passage(file: &Path, start: u64, target: &Path, work: &Work) -> Block {
    let rate = u64::from(Source::open(file).unwrap().rate);
    let range = start * rate..(start + excerpt::SECONDS) * rate;
    excerpt::cut(file, target, range, work).unwrap();
    Source::read_all(target).unwrap()
}

/// Write the loudest passage of every song as original (`A`) and as each master variant, and
/// print loudness, peaks and how far the hits stand out before their tail.
#[test]
#[ignore = "needs real separated songs"]
fn masters_for_listening() {
    let work = Work::new(CancellationToken::new());
    println!("song\tvariant\tlufs\ttrue_peak\tlimiting\tdeepest\tcrest\tcontrast");
    for song in songs() {
        let name = song.file_name().unwrap().to_string_lossy().into_owned();
        let source = song.join("original.wav");
        let rate = Source::open(&source).unwrap().rate;
        let start = excerpt::loudest(&source, &work).unwrap();
        let original = passage(
            &source,
            start,
            &out().join(format!("{name}-A-original.wav")),
            &work,
        );
        let before = windows(&original, rate);
        let hits = hits(&before);
        let profile = measure(&source, &work).unwrap();
        let crest = profile.usual_peak - profile.loudness.unwrap_or(0.0);
        println!(
            "{name}\tA\t{:.1}\t{:.2}\t-\t-\t{crest:.1}\t{:.1}\t{} hits",
            profile.loudness.unwrap_or(f64::NAN),
            profile.true_peak,
            contrast(&before, &hits),
            hits.len()
        );
        for (label, options, written) in variants() {
            let folder = tempfile::tempdir().unwrap();
            let master = folder.path().join("master.wav");
            let measured = render(
                &source,
                Some(&song),
                folder.path(),
                &master,
                options,
                None,
                &work,
            )
            .unwrap();
            let target = if written {
                out().join(format!("{name}-{label}.wav"))
            } else {
                folder.path().join("cut.wav")
            };
            let cut = passage(&master, start, &target, &work);
            let after = &measured.after;
            let sum = options.preset.target().impact.propose(&profile);
            let drums = measured.treatment.and_then(|treatment| treatment.drums);
            println!(
                "{name}\t{label}\t{:.1}\t{:.2}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\tsum {sum:?}\tdrums {:?}",
                after.loudness.unwrap_or(f64::NAN),
                after.true_peak,
                measured.depth.usual,
                measured.depth.deepest,
                after.usual_peak - after.loudness.unwrap_or(0.0),
                contrast(&windows(&cut, rate), &hits),
                drums.map(|settings| settings.transients)
            );
        }
    }
}

/// Prints how much shaping the drums changes the other tracks, next to "Mix anpassen" with +3 dB,
/// as `treatments_change_the_other_tracks` in `mastering/listening.rs` does for the compressor.
#[test]
#[ignore = "needs real separated songs"]
fn transients_change_the_other_tracks() {
    let work = Work::new(CancellationToken::new());
    let cases = [
        (3.0, 0.0),
        (4.0, 0.0),
        (5.0, 0.0),
        (6.0, 0.0),
        (-6.0, 0.0),
        (0.0, 2.0),
        (0.0, 3.0),
        (0.0, 4.0),
        (0.0, 6.0),
        (0.0, -6.0),
        (4.0, -6.0),
    ];
    println!("song\tattack\tsustain\tforeign_db\town_db");
    for song in songs() {
        let name = song.file_name().unwrap().to_string_lossy().into_owned();
        let file = Role::Drums.file(&song);
        if silent(&measure(&file, &work).unwrap()) {
            continue;
        }
        let rate = f64::from(Source::open(&file).unwrap().rate);
        let treatments = cases
            .iter()
            .map(|&(attack, sustain)| {
                Shaper::stage(Transients { attack, sustain }, rate)
                    .into_iter()
                    .collect()
            })
            .collect();
        let (changes, raw) = changes(&song, Role::Drums, treatments, &work);
        let factor = 20.0 * (amplitude(3.0) - 1.0_f64).log10();
        println!(
            "{name}\tmix+3\t\t{:.1}\t{:.1}",
            raw.foreign + factor,
            raw.own + factor
        );
        for ((attack, sustain), change) in cases.iter().zip(changes) {
            println!(
                "{name}\t{attack:+}\t{sustain:+}\t{:.1}\t{:.1}",
                change.foreign, change.own
            );
        }
    }
}
