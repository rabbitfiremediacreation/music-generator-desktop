//! Masters for listening to the proposals of the dynamic equalizer. `MUSIC_MASTER_SONGS_QA` names a
//! folder of WAV files, the masters land in `MUSIC_MASTER_SONGS_OUT`.
use super::{proposal::propose, DynamicEq, DynamicEqBand, DynamicEqBands};
use crate::{
    mastering::{
        audio::{Block, Source},
        chain::{Pass, Stage},
        curve_listening::{folder, songs, work},
        render::{measure, render},
        tests::{read, write},
        LoudnessTarget, Options, Style,
    },
    signal::biquad::amplitude,
    stems::wave::WaveFormat,
};
use std::path::Path;

/// The share of the time in which the clear band acts.
const OFTEN: f64 = 0.2;

/// Per song the master of today (`A`), with the proposal (`B`) and with a clear band as someone
/// might set it by hand (`C`), from the stereo mix, lowered to the same loudness. Prints the bands
/// and how far they lower the song.
#[test]
#[ignore = "needs real songs"]
fn masters_with_a_dynamic_equalizer() {
    let out = folder("MUSIC_MASTER_SONGS_OUT");
    let desk = tempfile::tempdir().unwrap();
    for song in songs() {
        let name = song.file_stem().unwrap().to_string_lossy().into_owned();
        let masters = [
            ("A-heute", DynamicEqBands::NONE),
            ("B-vorschlag", propose(&song, &work()).unwrap()),
            ("C-von-hand", clear(&song)),
        ];
        let masters = masters.map(|(label, bands)| {
            let (share, level) = effect(&song, &bands);
            println!("{name}-{label}\t{bands:?}");
            println!(
                "\tacts {:.1} % of the time, change {level:.1} dB",
                share * 100.0
            );
            let options = Options {
                style: Some(Style::Neutral),
                loudness: LoudnessTarget::Streaming,
                dynamic_eq: DynamicEq {
                    song: bands,
                    ..DynamicEq::OFF
                },
                ..Options::default()
            };
            let target = out.join(format!("{name}-{label}.wav"));
            let master = render(&song, None, desk.path(), &target, options, None, &work());
            (target, master.unwrap().after.loudness.unwrap())
        });
        let quieter = (masters.iter()).fold(f64::INFINITY, |low, (_, loudness)| low.min(*loudness));
        for (target, loudness) in &masters {
            lower(target, quieter - loudness);
        }
    }
}

/// A band that is meant to be heard: 6 dB around 3 kHz in the loudest parts of this range.
pub(super) fn clear(song: &Path) -> DynamicEqBands {
    let band = |threshold| DynamicEqBand {
        frequency: 3_000.0,
        q: 1.0,
        threshold,
        reduction: 6.0,
    };
    (-20..=6)
        .rev()
        .step_by(2)
        .map(|threshold| [band(f64::from(threshold))].into_iter().collect())
        .find(|bands| effect(song, bands).0 >= OFTEN)
        .unwrap()
}

fn lower(file: &Path, decibels: f64) {
    let Source { rate, .. } = Source::open(file).unwrap();
    let gain = amplitude(decibels);
    let quieter: Block = (read(file).iter())
        .map(|pair| pair.map(|sample| sample * gain))
        .collect();
    write(file, WaveFormat::Pcm24, rate, 2, &quieter);
}

/// What the bands take out of the song: the share of 50 ms windows that change and the level of the
/// change compared with the song, in decibels.
pub(super) fn effect(song: &Path, bands: &DynamicEqBands) -> (f64, f64) {
    let Source { rate, .. } = Source::open(song).unwrap();
    let work = work();
    let loudness = measure(song, &work).unwrap().loudness;
    let stages: Vec<Box<dyn Stage>> = bands.stage(loudness, rate.into()).into_iter().collect();
    let mut pass = Pass::open(song, stages, &work).unwrap();
    let mut treated = Block::new();
    let mut block = Block::new();
    loop {
        pass.read(&mut block).unwrap();
        if block.is_empty() {
            break;
        }
        treated.append(&mut block);
    }
    let original = read(song);
    let power = |frames: &[[f64; 2]]| frames.iter().flatten().map(|s| s * s).sum::<f64>();
    let change: Block = (original.iter().zip(&treated))
        .map(|(a, b)| [a[0] - b[0], a[1] - b[1]])
        .collect();
    let window = rate as usize / 20;
    let shares = (original.chunks(window).zip(change.chunks(window)))
        .filter(|(song, change)| power(change) > power(song) * 1e-4)
        .count();
    (
        shares as f64 / original.chunks(window).len() as f64,
        10.0 * (power(&change) / power(&original)).log10(),
    )
}
