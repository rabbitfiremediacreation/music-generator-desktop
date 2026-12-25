//! Where the program and the weights of a trainer come from.
use super::*;
use crate::{
    catalog::{catalog, required, Asset, Selection},
    training::{
        checks,
        options::Length,
        trainer::{self, Installation, Trainer, TRAINERS},
    },
    verification::install_for_test,
};

const ACE_STEP: &Trainer = &TRAINERS[0];
const ACE_STEP_XL: &Trainer = &TRAINERS[1];

/// A studio whose app contains a program for ACE-Step.
fn studio() -> Studio {
    let studio = Studio::new();
    let program = program(&studio);
    std::fs::create_dir_all(program.parent().unwrap()).unwrap();
    std::fs::write(program, "trainer").unwrap();
    let mut settings = studio.db().settings().unwrap();
    settings.models_dir = models(&studio).to_string_lossy().into();
    studio.db().save_settings(&settings).unwrap();
    studio
}

fn program(studio: &Studio) -> PathBuf {
    let resources = &studio.state.resources;
    resources.join("engine/training/ace-step/trainer")
}

fn models(studio: &Studio) -> PathBuf {
    studio.root.path().join("models")
}

fn locate(studio: &Studio) -> Installation {
    trainer::locate(&studio.state, ACE_STEP).unwrap()
}

fn asset(file: &str) -> Asset {
    let mut models = catalog().models.into_iter();
    models.find(|model| model.file == file).unwrap()
}

fn selection(synthesis: &str) -> Selection {
    Selection {
        provider: "ace-step".into(),
        synthesis: synthesis.into(),
        language: "acestep-5Hz-lm-0.6B-Q8_0.gguf".into(),
    }
}

/// The problems and the size of the download that the interface shows.
fn check(studio: &Studio) -> (Vec<&'static str>, u64) {
    let options = Length::Short.options(ACE_STEP, 1);
    let check = checks::started_training(&studio.state, ACE_STEP, &options, 0).unwrap();
    (check.problems, check.download_bytes)
}

#[test]
fn a_trainer_is_offered_once_its_program_is_part_of_the_app() {
    let studio = studio();
    let installation = locate(&studio);
    assert_eq!(installation.program, program(&studio));
    assert_eq!(installation.base, models(&studio));
    std::fs::remove_file(program(&studio)).unwrap();
    assert!(trainer::locate(&studio.state, ACE_STEP).is_none());
}

#[test]
fn only_the_missing_weights_are_downloaded() {
    let studio = studio();
    let size = |file| asset(file).estimated_bytes;
    let training = size("acestep-v15-sft-BF16.gguf");
    let shared = size("vae-BF16.gguf") + size("Qwen3-Embedding-0.6B-Q8_0.gguf");
    let (problems, bytes) = check(&studio);
    assert!(problems.contains(&"training_weights_missing"));
    assert_eq!(bytes, training + shared);

    let install = |synthesis| {
        install_for_test(&studio.db().root, &models(&studio), &[selection(synthesis)]);
    };
    install("acestep-v15-sft-Q8_0.gguf");
    let missing = locate(&studio).missing;
    let missing: Vec<_> = missing.iter().map(|model| model.file.as_str()).collect();
    assert_eq!(missing, ["acestep-v15-sft-BF16.gguf"]);
    assert_eq!(check(&studio).1, training);

    install("acestep-v15-sft-BF16.gguf");
    assert!(locate(&studio).missing.is_empty());
    let (problems, bytes) = check(&studio);
    assert!(!problems.contains(&"training_weights_missing"));
    assert_eq!(bytes, 0);
}

#[test]
fn the_larger_model_shares_the_program_and_all_weights_but_its_own() {
    let studio = studio();
    let sft = [selection("acestep-v15-sft-BF16.gguf")];
    install_for_test(&studio.db().root, &models(&studio), &sft);
    let xl = trainer::locate(&studio.state, ACE_STEP_XL).unwrap();
    assert_eq!(xl.program, locate(&studio).program);
    let missing: Vec<_> = xl.missing.iter().map(|model| model.file.as_str()).collect();
    assert_eq!(missing, ["acestep-v15-xl-sft-BF16.gguf"]);
    assert!(locate(&studio).missing.is_empty());
}

#[test]
fn unchecked_weights_only_need_their_check() {
    let studio = studio();
    std::fs::create_dir(models(&studio)).unwrap();
    for model in locate(&studio).missing {
        std::fs::write(models(&studio).join(model.file), "copied by hand").unwrap();
    }
    let (problems, bytes) = check(&studio);
    assert!(problems.contains(&"training_weights_missing"));
    assert_eq!(bytes, 0);
}

#[test]
fn every_trainer_that_is_part_of_the_app_names_weights_of_its_model() {
    let bundled = TRAINERS.iter().filter(|trainer| trainer.program.is_some());
    for trainer in bundled {
        assert!(!trainer.weights.is_empty());
        for file in trainer.weights {
            assert_eq!(asset(file).provider, trainer.provider);
        }
        let decoder = asset(trainer.weights[0]);
        assert_eq!(decoder.family, trainer.family);
        let files = required(&selection(&decoder.file)).unwrap();
        for file in trainer.weights {
            assert!(files.iter().any(|asset| asset.file == *file));
        }
    }
}
