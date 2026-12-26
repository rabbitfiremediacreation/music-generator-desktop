use super::*;
use crate::training::trainer;
use std::collections::BTreeSet;

/// Trains a small adapter from generated tones with the program and the weights of the
/// environment, and stops and continues it in between.
#[tokio::test]
#[ignore = "requires a trainer and its weights, see docs/lora-training/auftraege.md"]
async fn stable_audio_trains_stops_and_goes_on() {
    let trainer = trainer::find("stable-audio-3").unwrap();
    let installation = trainer::development(trainer).expect("the trainer is not installed");
    let lab = Lab::with(Studio::ready(3, 8).await, installation);
    let options = Options {
        steps: 30,
        checkpoint_every: 10,
        ..Length::Short.options(trainer, 3)
    };
    let id = jobs::start(lab.state(), &lab.studio.dataset, trainer.id, &options).unwrap();
    let stop = async {
        while lab.job(&id).completed < 5 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        assert!(jobs::stop(lab.state(), &id).unwrap());
    };
    tokio::join!(lab.work(), stop);
    let stopped = lab.job(&id);
    println!("{stopped:#?}");
    assert_eq!((stopped.status, stopped.error), (Status::Stopped, None));
    let last = *stopped.checkpoints.last().unwrap();
    assert!((5..30).contains(&last));

    jobs::resume(lab.state(), &id).unwrap();
    lab.work().await;
    let done = lab.job(&id);
    println!("{done:#?}");
    assert_eq!((done.status, done.error), (Status::Done, None));
    let expected = BTreeSet::from([10, 20, 30, last]);
    assert!(done.checkpoints.iter().eq(&expected));
    assert!(done.peak_memory_bytes.unwrap() > 0);
    for step in [None, Some(10), Some(last), Some(30)] {
        let adapter = jobs::adapter(lab.db(), &id, step).unwrap();
        for file in ["adapter_model.safetensors", "adapter_config.json"] {
            assert!(adapter.join(file).metadata().unwrap().len() > 0);
        }
    }
    let left = std::fs::read_dir(lab.folder(&id).join("work")).unwrap();
    let left: Vec<_> = left.map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(left, ["checkpoints"]);
}
