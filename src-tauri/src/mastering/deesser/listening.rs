//! What the de-esser does to real separated vocals, from the songs of `mastering/listening.rs`.
use super::Deesser;
use crate::{
    mastering::{
        audio::{Block, Source},
        bleed::changes,
        chain::Stage,
        listening::songs,
        render::measure,
        track_plan::{silent, Role},
        work::Work,
        Spectral,
    },
    signal::{
        biquad::amplitude,
        fft::{pair_power, Spectrum, Transform, SIZE},
    },
};
use std::{ops::Range, time::Instant};
use tokio_util::sync::CancellationToken;

/// Mean power per bin of the sibilants (5 to 10 kHz), the body (200 Hz to 4 kHz) and the whole
/// voice in one frame.
#[derive(Clone, Copy)]
struct Bands {
    sibilants: f64,
    body: f64,
    whole: f64,
}

/// The bands of every frame of `SIZE`, one after another.
fn bands(block: &Block, rate: f64) -> Vec<Bands> {
    let transform = Transform::new();
    let mut spectrum: Box<Spectrum> = Box::new([[0.0; 2]; SIZE]);
    let bins = |from: f64, to: f64| {
        let bin = |hz: f64| (hz * SIZE as f64 / rate).round() as usize;
        bin(from)..bin(to)
    };
    let (sibilants, body, whole) = (
        bins(5_000.0, 10_000.0),
        bins(200.0, 4_000.0),
        bins(80.0, 16_000.0),
    );
    block
        .as_chunks::<SIZE>()
        .0
        .iter()
        .map(|frame| {
            transform.analyze_pair(frame, &mut spectrum);
            let mean = |range: &Range<usize>| {
                range
                    .clone()
                    .map(|bin| pair_power(&spectrum, bin))
                    .sum::<f64>()
                    / range.len() as f64
            };
            Bands {
                sibilants: mean(&sibilants),
                body: mean(&body),
                whole: mean(&whole),
            }
        })
        .collect()
}

fn decibels(power: f64) -> f64 {
    10.0 * power.max(1e-30).log10()
}

/// The value below which `share` of the values lie.
fn quantile(values: &[f64], share: f64) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted[((sorted.len() - 1) as f64 * share).round() as usize]
}

/// How the de-esser changed one track, from its frames before and after.
struct Effect {
    /// 95th percentile of sibilants over body in decibels, before and after.
    sibilance: (f64, f64),
    /// Share of frames whose sibilants sank by more than 1 dB.
    lowered: f64,
    /// Median change of the sibilants of a frame in decibels, near zero unless the voice dulls.
    typical: f64,
    /// Change of all sibilants together in decibels.
    sibilants: f64,
}

impl Effect {
    /// Compare the frames where the voice sounds, at most 30 dB below its loud frames.
    fn of(before: &[Bands], after: &[Bands]) -> Self {
        let levels: Vec<f64> = before.iter().map(|bands| decibels(bands.whole)).collect();
        let loud = quantile(&levels, 0.95);
        let active: Vec<usize> = (0..before.len())
            .filter(|&frame| levels[frame] > loud - 30.0)
            .collect();
        let sibilance = |frames: &[Bands]| {
            let ratios: Vec<f64> = active
                .iter()
                .map(|&frame| decibels(frames[frame].sibilants / frames[frame].body))
                .collect();
            quantile(&ratios, 0.95)
        };
        let changes: Vec<f64> = active
            .iter()
            .map(|&frame| decibels(after[frame].sibilants / before[frame].sibilants))
            .collect();
        let lowered = changes.iter().filter(|&&change| change < -1.0).count();
        let total = |frames: &[Bands]| decibels(active.iter().map(|&f| frames[f].sibilants).sum());
        Self {
            sibilance: (sibilance(before), sibilance(after)),
            lowered: lowered as f64 / active.len() as f64,
            typical: quantile(&changes, 0.5),
            sibilants: total(after) - total(before),
        }
    }
}

/// Prints for the vocals of every song what the de-esser changes, see `Effect`, how far what it
/// changes in the other tracks stays below "Mix anpassen" with +3 dB, and how long it takes.
/// Silent vocals are left out, as the master leaves them out.
#[test]
#[ignore = "needs real separated songs"]
fn deesser_on_real_vocals() {
    let work = Work::new(CancellationToken::new());
    println!("song\tsibilance_before\tsibilance_after\tlowered_%\ttypical_db\tsibilants_db\tbleed_db\tseconds");
    for song in songs() {
        let name = song.file_name().unwrap().to_string_lossy().into_owned();
        let file = Role::Vocals.file(&song);
        if silent(&measure(&file, &work).unwrap()) {
            println!("{name}\tsilent");
            continue;
        }
        let rate = f64::from(Source::open(&file).unwrap().rate);
        let raw = Source::read_all(&file).unwrap();
        let mut processed = raw.clone();
        let started = Instant::now();
        deesser(rate).process(&mut processed);
        let seconds = started.elapsed().as_secs_f64();
        let effect = Effect::of(&bands(&raw, rate), &bands(&processed, rate));
        let (bleed, reference) = changes(&song, Role::Vocals, vec![vec![deesser(rate)]], &work);
        let mix_plus_3 = reference.foreign + 20.0 * (amplitude(3.0) - 1.0).log10();
        println!(
            "{name}\t{:.1}\t{:.1}\t{:.1}\t{:.2}\t{:.2}\t{:.1}\t{seconds:.2}",
            effect.sibilance.0,
            effect.sibilance.1,
            100.0 * effect.lowered,
            effect.typical,
            effect.sibilants,
            bleed[0].foreign - mix_plus_3,
        );
    }
}

fn deesser(rate: f64) -> Box<dyn Stage> {
    Deesser::stage(Spectral::Strong.deesser(), rate).unwrap()
}
