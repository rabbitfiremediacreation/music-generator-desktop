use crate::{
    catalog::catalog,
    training::{
        options::{Length, Options},
        trainer::{find, TRAINERS},
    },
};

fn steps(clips: u32) -> [u32; 3] {
    Length::ALL.map(|length| length.options(&TRAINERS[0], clips).steps)
}

#[test]
fn the_length_counts_passes_over_the_clips_within_limits() {
    assert_eq!(steps(1), [100, 250, 500]);
    assert_eq!(steps(20), [500, 1_000, 2_000]);
    assert_eq!(steps(10_000), [1_000, 2_500, 5_000]);
}

#[test]
fn every_trainer_offers_valid_options_and_trains_a_family_of_the_catalog() {
    for trainer in &TRAINERS {
        for length in Length::ALL {
            let options = length.options(trainer, 12);
            assert!(options.valid());
            assert!(options.checkpoint_every <= options.steps);
            assert_eq!((options.rank, options.alpha), (trainer.rank, trainer.alpha));
        }
        assert!(catalog()
            .models
            .iter()
            .any(|model| model.provider == trainer.provider && model.family == trainer.family));
        assert_eq!(find(trainer.id).unwrap().name, trainer.name);
    }
    assert!(find("unknown").is_err());
}

#[test]
fn options_no_trainer_accepts_are_refused() {
    let valid = Length::Short.options(&TRAINERS[0], 12);
    type Change = fn(&mut Options);
    let changes: [Change; 6] = [
        |options| options.rank = 0,
        |options| options.alpha = 0,
        |options| options.steps = 0,
        |options| options.learning_rate = f64::NAN,
        |options| options.batch_size = 65,
        |options| options.checkpoint_every = 0,
    ];
    for change in changes {
        let mut options = valid.clone();
        change(&mut options);
        assert!(!options.valid(), "{options:?}");
        assert!(options.checkpoints_after(0) > 0);
    }
}
