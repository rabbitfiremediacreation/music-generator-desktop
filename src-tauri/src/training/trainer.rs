//! The trainers the app knows, and where their programs and weights come from.
use crate::error::{message, Result};
use std::path::PathBuf;

const GIB: u64 = 1 << 30;

/// A separate program that trains adapters for one family of models. How it works inside is
/// unknown to the app, which only speaks the protocol in `docs/lora-training/auftraege.md`.
pub struct Trainer {
    pub id: &'static str,
    pub name: &'static str,
    /// Provider and family of the model that is trained, as in the model catalog.
    pub provider: &'static str,
    pub family: &'static str,
    /// The sample rate of its clips in hertz.
    pub rate: u32,
    /// Less memory than this rules the training out.
    pub minimum_memory: Option<u64>,
    pub recommended: Option<Recommendation>,
    pub rank: u32,
    pub alpha: u32,
    pub learning_rate: f64,
    /// The size of a checkpoint grows with the rank.
    pub checkpoint_bytes_per_rank: u64,
    /// The text of the interface about the license of the weights and the adapter.
    pub license: &'static str,
}

/// Less memory than this may not be enough once a clip is longer than `seconds`.
pub struct Recommendation {
    pub memory: u64,
    pub seconds: f64,
}

pub static TRAINERS: [Trainer; 2] = [
    Trainer {
        id: "ace-step",
        name: "ACE-Step 1.5 SFT",
        provider: "ace-step",
        family: "acestep-v15-sft",
        rate: 48_000,
        minimum_memory: Some(24 * GIB),
        recommended: None,
        rank: 32,
        alpha: 64,
        learning_rate: 1e-4,
        checkpoint_bytes_per_rank: 3_000_000,
        license: "training_license_ace_step",
    },
    Trainer {
        id: "stable-audio-3",
        name: "Stable Audio 3 Small Music",
        provider: "stable-audio-3",
        family: "stable-audio-3-small-music",
        rate: 44_100,
        minimum_memory: None,
        recommended: Some(Recommendation {
            memory: 24 * GIB,
            seconds: 30.0,
        }),
        rank: 16,
        alpha: 16,
        learning_rate: 1e-4,
        checkpoint_bytes_per_rank: 1_200_000,
        license: "training_license_stable_audio_3",
    },
];

pub fn find(id: &str) -> Result<&'static Trainer> {
    let mut trainers = TRAINERS.iter();
    trainers
        .find(|trainer| trainer.id == id)
        .ok_or_else(|| message("training_not_installed"))
}

/// A trainer that is ready to run on this computer.
#[derive(Clone, Debug)]
pub(crate) struct Installation {
    pub program: PathBuf,
    /// The folder with the weights it trains on.
    pub base: PathBuf,
}

/// The only place that knows where the program and the weights of a trainer come from.
///
/// There is no installer yet. Development builds read both paths from the environment, for example
/// `MUSIC_GENERATOR_DEV_TRAINER_ACE_STEP` and `MUSIC_GENERATOR_DEV_TRAINER_ACE_STEP_BASE`.
pub(super) fn locate(trainer: &Trainer) -> Option<Installation> {
    if !cfg!(debug_assertions) {
        return None;
    }
    let name = trainer.id.to_ascii_uppercase().replace('-', "_");
    let path = |suffix: &str| {
        let variable = format!("MUSIC_GENERATOR_DEV_TRAINER_{name}{suffix}");
        std::env::var_os(variable).map(PathBuf::from)
    };
    let installation = Installation {
        program: path("")?,
        base: path("_BASE")?,
    };
    (installation.program.is_file() && installation.base.is_dir()).then_some(installation)
}
