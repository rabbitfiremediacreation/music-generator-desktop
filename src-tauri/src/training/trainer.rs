//! The trainers the app knows, and where their programs and weights come from.
mod weights;

use crate::{
    catalog::Asset,
    error::{message, Result},
    mlx_build::native_program,
    state::AppState,
};
use std::path::PathBuf;
pub(super) use weights::download;

const GIB: u64 = 1 << 30;

/// A separate program that trains adapters for one family of models. How it works inside is
/// unknown to the app, which only speaks the protocol in `docs/lora-training/README.md`.
pub struct Trainer {
    pub id: &'static str,
    pub name: &'static str,
    /// Provider and family of the model that is trained, as in the model catalog.
    pub provider: &'static str,
    pub family: &'static str,
    /// Its program among the resources of the app. Not every system has it.
    pub program: Option<&'static str>,
    /// The files of the model catalog it trains on.
    pub weights: &'static [&'static str],
    /// The sample rate of its clips in hertz.
    pub rate: u32,
    /// Less memory than this rules the training out. An estimate from the peak on a Mac with 64 GB, see
    /// `docs/lora-training`.
    pub minimum_memory: Option<u64>,
    pub recommended: Option<Recommendation>,
    pub rank: u32,
    pub alpha: u32,
    pub learning_rate: f64,
    /// The size of a checkpoint grows with the rank.
    pub checkpoint_bytes_per_rank: u64,
    /// So does what is only needed to go on. For a moment there are two of them, and none after the
    /// training.
    pub state_bytes_per_rank: u64,
    /// The text of the interface about the license of the weights and the adapter.
    pub license: &'static str,
}

/// Less memory than this may not be enough once a clip is longer than `seconds`. The warning is a
/// text of the interface.
pub struct Recommendation {
    pub memory: u64,
    pub seconds: f64,
    pub warning: &'static str,
}

/// One program trains both models of ACE-Step. The request tells it which.
const ACE_STEP_PROGRAM: &str = "engine/training/ace-step/trainer";

pub static TRAINERS: [Trainer; 3] = [
    Trainer {
        id: "ace-step",
        name: "ACE-Step 1.5 SFT",
        provider: "ace-step",
        family: "acestep-v15-sft",
        program: Some(ACE_STEP_PROGRAM),
        weights: &[
            "acestep-v15-sft-BF16.gguf",
            "vae-BF16.gguf",
            "Qwen3-Embedding-0.6B-Q8_0.gguf",
        ],
        rate: 48_000,
        minimum_memory: Some(16 * GIB),
        recommended: Some(Recommendation {
            memory: 24 * GIB,
            seconds: 0.0,
            warning: "training_memory_tight",
        }),
        rank: 32,
        alpha: 64,
        learning_rate: 1e-4,
        checkpoint_bytes_per_rank: 2_760_000,
        state_bytes_per_rank: 11_020_000,
        license: "training_license_ace_step",
    },
    Trainer {
        id: "ace-step-xl",
        name: "ACE-Step 1.5 XL SFT",
        provider: "ace-step",
        family: "acestep-v15-xl-sft",
        program: Some(ACE_STEP_PROGRAM),
        weights: &[
            "acestep-v15-xl-sft-BF16.gguf",
            "vae-BF16.gguf",
            "Qwen3-Embedding-0.6B-Q8_0.gguf",
        ],
        rate: 48_000,
        minimum_memory: Some(32 * GIB),
        recommended: Some(Recommendation {
            memory: 48 * GIB,
            seconds: 0.0,
            warning: "training_memory_tight",
        }),
        rank: 32,
        alpha: 64,
        learning_rate: 1e-4,
        checkpoint_bytes_per_rank: 5_250_000,
        state_bytes_per_rank: 20_980_000,
        license: "training_license_ace_step",
    },
    Trainer {
        id: "stable-audio-3",
        name: "Stable Audio 3 Small Music",
        provider: "stable-audio-3",
        family: "stable-audio-3-small-music",
        program: None,
        weights: &[],
        rate: 44_100,
        minimum_memory: None,
        recommended: Some(Recommendation {
            memory: 24 * GIB,
            seconds: 30.0,
            warning: "training_memory_warning",
        }),
        rank: 16,
        alpha: 16,
        learning_rate: 1e-4,
        checkpoint_bytes_per_rank: 1_200_000,
        state_bytes_per_rank: 0,
        license: "training_license_stable_audio_3",
    },
];

pub fn find(id: &str) -> Result<&'static Trainer> {
    let mut trainers = TRAINERS.iter();
    trainers
        .find(|trainer| trainer.id == id)
        .ok_or_else(|| message("training_not_installed"))
}

/// A trainer whose program is on this computer.
#[derive(Clone, Debug)]
pub(crate) struct Installation {
    pub program: PathBuf,
    /// The folder with the weights it trains on.
    pub base: PathBuf,
    /// The weights that still have to be downloaded.
    pub missing: Vec<Asset>,
}

/// The only place that knows where the program and the weights of a trainer come from. The program
/// belongs to the app, the weights to the models folder of the settings.
pub(super) fn locate(state: &AppState, trainer: &Trainer) -> Option<Installation> {
    if let Some(installation) = development(trainer) {
        return Some(installation);
    }
    let program = native_program(&state.resources.join(trainer.program?));
    let base = PathBuf::from(state.db.settings().ok()?.models_dir);
    program.is_file().then(|| Installation {
        program,
        missing: weights::missing(&state.db.root, &base, trainer),
        base,
    })
}

/// Development builds can use another program, for example the Python trainers. Both paths come from
/// the environment, for example `MUSIC_GENERATOR_DEV_TRAINER_ACE_STEP` and
/// `MUSIC_GENERATOR_DEV_TRAINER_ACE_STEP_BASE`.
pub(super) fn development(trainer: &Trainer) -> Option<Installation> {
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
        missing: Vec::new(),
    };
    (installation.program.is_file() && installation.base.is_dir()).then_some(installation)
}
