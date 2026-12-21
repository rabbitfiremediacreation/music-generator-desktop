//! Measures how much treating one track changes the sound of the others. In every bin of a short
//! spectrum the loudest track owns the sound. Whatever the treatment of a track changes in bins
//! that other tracks own changes their sound, because the master adds `treated - raw` to the song.
use super::{
    audio::Block,
    chain::{Pass, Stage},
    track_plan::{Role, ROLES},
    work::Work,
};
use crate::signal::fft::{pair_power, Spectrum, Transform, SIZE};
use std::path::Path;

/// Change relative to the song in the bins of the other tracks and in its own bins, in decibels.
#[derive(Debug)]
pub(super) struct Change {
    pub foreign: f64,
    pub own: f64,
}

/// Sums of power in the bins of the other tracks and in the own bins.
#[derive(Default, Clone, Copy)]
struct Sums {
    foreign: f64,
    own: f64,
}

impl Sums {
    fn add(&mut self, own: bool, power: f64) {
        if own {
            self.own += power;
        } else {
            self.foreign += power;
        }
    }

    fn relative(self, song: Self) -> Change {
        let decibels = |part: f64, whole: f64| 10.0 * (part.max(1e-30) / whole).log10();
        Change {
            foreign: decibels(self.foreign, song.foreign),
            own: decibels(self.own, song.own),
        }
    }
}

/// The change for every list of stages, and for the raw track itself as reference: a gain `g`
/// changes `(g - 1)²` of its power.
pub(super) fn changes(
    tracks: &Path,
    role: Role,
    treatments: Vec<Vec<Box<dyn Stage>>>,
    work: &Work,
) -> (Vec<Change>, Change) {
    let open = |stages| Pass::open(&role.file(tracks), stages, work).unwrap();
    let mut raw: Vec<_> = ROLES
        .iter()
        .map(|other| Pass::open(&other.file(tracks), Vec::new(), work).unwrap())
        .collect();
    let mut treated: Vec<_> = treatments.into_iter().map(open).collect();
    let index = ROLES.iter().position(|other| *other == role).unwrap();
    let transform = Transform::new();
    let (mut song, mut own_raw) = (Sums::default(), Sums::default());
    let mut sums = vec![Sums::default(); treated.len()];
    let mut blocks = vec![Block::new(); ROLES.len()];
    let mut block = Block::new();
    let mut spectra = vec![Box::new([[0.0; 2]; SIZE]) as Box<Spectrum>; ROLES.len() + 1];
    loop {
        for (pass, block) in raw.iter_mut().zip(&mut blocks) {
            pass.read(block).unwrap();
        }
        if blocks[0].len() < SIZE {
            break;
        }
        let mut changed = Vec::new();
        for pass in &mut treated {
            pass.read(&mut block).unwrap();
            changed.push(block.clone());
        }
        for first in (0..blocks[0].len() - SIZE + 1).step_by(SIZE) {
            let frames = first..first + SIZE;
            for (spectrum, block) in spectra.iter_mut().zip(&blocks) {
                transform.analyze_pair(&block[frames.clone()], spectrum);
            }
            let mixture: Block = (frames.clone())
                .map(|frame| [0, 1].map(|side| blocks.iter().map(|block| block[frame][side]).sum()))
                .collect();
            transform.analyze_pair(&mixture, &mut spectra[ROLES.len()]);
            let owners: Vec<bool> = (1..SIZE / 2)
                .map(|bin| {
                    let powers = (0..ROLES.len()).map(|track| pair_power(&spectra[track], bin));
                    let loudest = powers
                        .enumerate()
                        .max_by(|a, b| a.1.total_cmp(&b.1))
                        .unwrap()
                        .0;
                    loudest == index
                })
                .collect();
            for (bin, own) in (1..SIZE / 2).zip(&owners) {
                song.add(*own, pair_power(&spectra[ROLES.len()], bin));
                own_raw.add(*own, pair_power(&spectra[index], bin));
            }
            let mut difference: Spectrum = [[0.0; 2]; SIZE];
            for (treated, sums) in changed.iter().zip(&mut sums) {
                let delta: Block = frames
                    .clone()
                    .map(|frame| {
                        [0, 1].map(|side| treated[frame][side] - blocks[index][frame][side])
                    })
                    .collect();
                transform.analyze_pair(&delta, &mut difference);
                for (bin, own) in (1..SIZE / 2).zip(&owners) {
                    sums.add(*own, pair_power(&difference, bin));
                }
            }
        }
    }
    let changes = sums.into_iter().map(|sums| sums.relative(song)).collect();
    (changes, own_raw.relative(song))
}
