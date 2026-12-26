use super::*;
use crate::{
    catalog::Selection,
    training::{checks, origin::Origin, trainer::find},
};

type Change = fn(&mut Bench);

/// What can go missing between the start by the user and the actual start.
const SHORTAGES: [(Change, &str); 4] = [
    (|bench| bench.installation = None, "training_not_installed"),
    (
        |bench| {
            let installation = bench.installation.as_mut().unwrap();
            installation.missing = crate::catalog::catalog().models;
        },
        "training_weights_missing",
    ),
    (|bench| bench.memory = 15 << 30, "training_memory"),
    (|bench| bench.free = 1 << 30, "training_disk_space"),
];

#[tokio::test]
async fn a_training_the_computer_cannot_run_is_not_accepted() {
    for (change, problem) in SHORTAGES {
        let lab = Lab::new(COMPLETE).await;
        change(&mut lab.bench.lock().unwrap());
        assert_eq!(lab.start().unwrap_err().to_string(), problem);
        assert!(lab.db().claim_work().unwrap().is_none());
    }
}

#[tokio::test]
async fn the_checks_are_repeated_when_the_training_begins() {
    for (change, problem) in SHORTAGES {
        let lab = Lab::new(COMPLETE).await;
        let id = lab.start().unwrap();
        change(&mut lab.bench.lock().unwrap());
        lab.work().await;
        let job = lab.job(&id);
        assert_eq!(job.status, Status::Failed);
        assert_eq!(job.error.unwrap(), problem);
        assert!(!lab.folder(&id).exists());
    }
}

#[tokio::test]
async fn an_unfinished_dataset_is_refused_at_both_times() {
    let lab = Lab::new(COMPLETE).await;
    let id = lab.start().unwrap();
    lab.studio
        .caption(&lab.studio.dataset().recordings[0].clips[0].id, "");
    lab.work().await;
    assert_eq!(lab.job(&id).error.unwrap(), "training_not_ready");
    assert_eq!(lab.start().unwrap_err().to_string(), "training_not_ready");
    let refused = jobs::resume(lab.state(), &id).unwrap_err();
    assert_eq!(refused.to_string(), "training_not_ready");
}

#[tokio::test]
async fn recordings_of_flash_train_no_other_model() {
    let lab = Lab::new(COMPLETE).await;
    let origin = Origin {
        model: Some(Selection::of_provider(crate::flash::PROVIDER.into())),
        ..Default::default()
    };
    let origin = serde_json::to_string(&origin).unwrap();
    lab.db()
        .lock()
        .execute("UPDATE training_recordings SET origin=?1", [origin])
        .unwrap();
    assert_eq!(lab.start().unwrap_err().to_string(), "training_origin");
}

#[tokio::test]
async fn long_clips_only_warn_on_a_small_computer() {
    let lab = Lab::new(COMPLETE).await;
    let stable_audio = find("stable-audio-3").unwrap();
    let warnings = |seconds: f64, memory: u64| {
        lab.bench.lock().unwrap().memory = memory << 30;
        let mut dataset = lab.studio.dataset();
        dataset.recordings[0].clips[0].end = seconds;
        let check = checks::new_training(lab.state(), stable_audio, &options(), &dataset).unwrap();
        assert!(check.problems.is_empty());
        check.warnings
    };
    assert_eq!(warnings(31.0, 15), ["training_memory_warning"]);
    assert!(warnings(30.0, 15).is_empty());
    assert!(warnings(31.0, 24).is_empty());
}

#[tokio::test]
async fn ace_step_warns_whatever_the_length_and_xl_needs_more_memory() {
    let lab = Lab::new(COMPLETE).await;
    for (trainer, minimum, comfortable) in [("ace-step", 16, 24), ("ace-step-xl", 32, 48)] {
        let check = |memory: u64| {
            lab.bench.lock().unwrap().memory = memory << 30;
            let (trainer, dataset) = (find(trainer).unwrap(), lab.studio.dataset());
            checks::new_training(lab.state(), trainer, &options(), &dataset).unwrap()
        };
        assert_eq!(check(minimum - 1).problems, ["training_memory"]);
        assert!(check(minimum).problems.is_empty());
        assert_eq!(check(minimum).warnings, ["training_memory_tight"]);
        assert!(check(comfortable).warnings.is_empty());
    }
}

#[tokio::test]
async fn held_out_clips_need_as_much_space_as_trained_ones() {
    let lab = Lab::new(COMPLETE).await;
    let mut dataset = lab.studio.dataset();
    let required = |dataset: &Dataset| {
        let check = checks::new_training(lab.state(), &TRAINERS[0], &options(), dataset);
        check.unwrap().required_bytes
    };
    let before = required(&dataset);
    dataset.recordings[1].split = Split::HeldOut;
    assert_eq!(required(&dataset), before);
}

#[tokio::test]
async fn a_continued_training_needs_space_for_its_remaining_checkpoints_only() {
    let lab = Lab::new(COMPLETE).await;
    let options = Options {
        checkpoint_every: 10,
        ..options()
    };
    let required = |completed| {
        checks::started_training(lab.state(), &TRAINERS[0], &options, completed)
            .unwrap()
            .required_bytes
    };
    assert_eq!(required(0) - required(90), 9 * 32 * 2_760_000);
}
