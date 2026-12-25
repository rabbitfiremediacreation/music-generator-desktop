use super::*;

#[tokio::test]
async fn a_training_leaves_its_adapter_checkpoints_and_measurements() {
    let lab = Lab::new(COMPLETE).await;
    let id = lab.start().unwrap();
    assert_eq!(lab.job(&id).status, Status::Queued);
    let shown = lab.work().await;

    let job = lab.job(&id);
    assert_eq!((job.status, job.error), (Status::Done, None));
    assert_eq!((job.completed, job.total), (100, 100));
    assert_eq!(job.checkpoints, [50, 100]);
    assert_eq!(job.losses, [(1, 0.8), (2, 0.6), (100, 0.4)]);
    assert_eq!(job.peak_memory_bytes, Some(4_500_000_000));
    assert!(job.seconds > 0.0 && job.finished_at.is_some());
    let phases: Vec<_> = shown.iter().map(|update| update.progress.phase).collect();
    let expected = ["training_prepare", "training_cache", "training_train"];
    assert!(expected.iter().all(|phase| phases.contains(phase)));
    assert_eq!(shown.last().unwrap().overall_percent, 100);

    for step in [None, Some(50), Some(100)] {
        let adapter = jobs::adapter(lab.db(), &id, step).unwrap();
        assert!(adapter.join("adapter_model.safetensors").is_file());
    }
    assert!(jobs::adapter(lab.db(), &id, Some(7)).is_err());
    let folder = lab.folder(&id);
    assert!(!folder.join("audio").exists());
    let left = std::fs::read_dir(folder.join("work")).unwrap();
    let left: Vec<_> = left.map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(left, ["checkpoints"]);
}

#[tokio::test]
async fn the_request_describes_the_training_clips_and_the_options() {
    let lab = Lab::new(COMPLETE).await;
    let trigger = crate::training::dataset::DatasetChange {
        trigger_word: Some("nightsong".into()),
        ..Default::default()
    };
    let dataset = &lab.studio.dataset;
    lab.db().update_training_dataset(dataset, &trigger).unwrap();
    let job = lab.trained().await;
    let request: serde_json::Value = serde_json::from_slice(&lab.request(&job.id)).unwrap();
    let base = lab.bench().installation.unwrap().base;
    assert_eq!(request["base"], base.to_str().unwrap());
    assert_eq!(request["model"], "acestep-v15-sft");
    assert_eq!(request["trigger"], "nightsong");
    assert_eq!(request["items"].as_array().unwrap().len(), 2);
    assert_eq!(request["items"][0]["caption"], "Take 0");
    assert_eq!(request.get("held_out"), None);
    assert_eq!(request["options"], serde_json::to_value(options()).unwrap());
    let inside = |name: &str| lab.folder(&job.id).join(name);
    assert_eq!(request["work"], inside("work").to_str().unwrap());
    assert_eq!(request["output"], inside("output").to_str().unwrap());
}

#[tokio::test]
async fn the_request_names_the_larger_model() {
    let lab = Lab::new(COMPLETE).await;
    let dataset = &lab.studio.dataset;
    let id = jobs::start(lab.state(), dataset, "ace-step-xl", &options()).unwrap();
    lab.work().await;
    let request: serde_json::Value = serde_json::from_slice(&lab.request(&id)).unwrap();
    assert_eq!(request["model"], "acestep-v15-xl-sft");
}

/// Take 1 is only for the listening test and the measurement.
fn hold_out(lab: &Lab) {
    let change = RecordingChange {
        split: Some(Split::HeldOut),
        ..Default::default()
    };
    let recording = &lab.studio.dataset().recordings[1].id;
    lab.db()
        .update_training_recording(recording, &change)
        .unwrap();
}

#[tokio::test]
async fn held_out_clips_are_measured_and_not_trained() {
    let lab = Lab::new("").await;
    hold_out(&lab);
    lab.trainer(&COMPLETE.replace("loss 1 0.8", "held_out 0 0.9\nloss 1 0.8\nheld_out 50 0.7"));
    let job = lab.trained().await;
    assert_eq!(job.held_out, [(0, 0.9), (50, 0.7)]);
    let request: serde_json::Value = serde_json::from_slice(&lab.request(&job.id)).unwrap();
    let captions = |list: &str| -> Vec<String> {
        let items = request[list].as_array().unwrap().iter();
        items
            .map(|item| item["caption"].as_str().unwrap().into())
            .collect()
    };
    assert_eq!(captions("items"), ["Take 0"]);
    assert_eq!(captions("held_out"), ["Take 1"]);
}

#[tokio::test]
async fn an_error_in_a_held_out_clip_names_it() {
    let lab =
        Lab::new(r#"say '{"type":"error","code":"audio_unreadable","item":1}'; exit 1"#).await;
    hold_out(&lab);
    assert_eq!(lab.trained().await.error_clip.as_deref(), Some("Take 1"));
}

#[tokio::test]
async fn every_error_of_a_trainer_has_a_text_and_names_the_clip() {
    let texts = include_str!("../../../../../frontend/training/jobs/locales/en.ts");
    let lab = Lab::new("").await;
    for code in [
        "invalid_request",
        "base_missing",
        "base_mismatch",
        "audio_unreadable",
        "audio_too_long",
        "checkpoint_mismatch",
        "accelerator_missing",
        "out_of_memory",
        "training_diverged",
        "training_failed",
    ] {
        lab.trainer(&format!(
            r#"say '{{"type":"error","code":"{code}","item":1}}'; exit 1"#
        ));
        let job = lab.trained().await;
        assert_eq!(job.status, Status::Failed);
        assert_eq!(job.error, Some(format!("training_error_{code}")));
        assert_eq!(job.error_clip.as_deref(), Some("Take 1"));
        assert!(texts.contains(&job.error.unwrap()), "{code}");
    }
    lab.trainer(r#"say '{"type":"error","code":"from_the_future"}'; exit 1"#);
    let job = lab.trained().await;
    assert_eq!(job.error.unwrap(), "training_error_training_failed");
    assert_eq!(job.error_clip, None);
}

#[tokio::test]
async fn a_program_that_ends_without_a_result_has_failed() {
    let lab = Lab::new("").await;
    for script in ["", "exit 3", "kill -9 $$"] {
        lab.trainer(script);
        let job = lab.trained().await;
        assert_eq!(job.status, Status::Failed, "{script}");
        assert_eq!(job.error.unwrap(), "training_error_training_failed");
    }
}

#[tokio::test]
async fn garbage_between_the_events_is_ignored() {
    let garbage = r#"
printf 'loading\377\376 weights\n\n'
say '{"type":"progress","phase":"dancing","completed":1,"total":2}'
say '{"type":"surprise"}'
say '[1,2'
"#;
    let lab = Lab::new(&format!("{garbage}{COMPLETE}{garbage}")).await;
    let job = lab.trained().await;
    assert_eq!((job.status, job.checkpoints), (Status::Done, vec![50, 100]));
}

#[tokio::test]
async fn files_outside_the_job_are_not_accepted() {
    let elsewhere = r#"
adapter "$work/../../../../elsewhere"
say "{\"type\":\"checkpoint\",\"step\":5,\"folder\":\"$work/../../../../elsewhere\"}"
output=$work/../../../../elsewhere
result
"#;
    let lab = Lab::new(&format!("checkpoint 1\nmkdir -p \"$output\"\n{elsewhere}")).await;
    let job = lab.trained().await;
    assert_eq!(job.status, Status::Failed);
    assert_eq!(job.checkpoints, [1]);
}
