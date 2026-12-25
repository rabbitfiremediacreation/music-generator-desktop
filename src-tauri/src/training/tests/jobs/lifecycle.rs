use super::*;

/// Trains to the first checkpoint and waits there. A second start finds the checkpoint and
/// finishes.
const IN_TWO_RUNS: &str = r#"
if [ -d "$work/checkpoints/step-40" ]; then
  progress train 40 100
  checkpoint 100
  result
  exit 0
fi
mkdir -p "$work/cache"
progress train 0 100
held_out 0 0.9
wait_for_stop
checkpoint 40
exit 143
"#;

#[tokio::test]
async fn a_stopped_training_goes_on_with_the_clips_it_began_with() {
    let lab = Lab::new(IN_TWO_RUNS).await;
    let id = lab.start().unwrap();
    lab.work_and_stop(&id).await;
    let job = lab.job(&id);
    assert_eq!((job.status, job.error), (Status::Stopped, None));
    assert_eq!(job.checkpoints, [40]);
    assert!(jobs::adapter(lab.db(), &id, Some(40)).unwrap().is_dir());
    assert!(jobs::adapter(lab.db(), &id, None).is_err());

    let before = lab.request(&id);
    let clip = &lab.studio.dataset().recordings[0].clips[0].id;
    lab.studio.caption(clip, "");
    assert!(!lab.studio.dataset().ready);
    jobs::resume(lab.state(), &id).unwrap();
    lab.work().await;
    let job = lab.job(&id);
    assert_eq!((job.status, job.checkpoints), (Status::Done, vec![40, 100]));
    assert_eq!(lab.request(&id), before);
    assert!(jobs::resume(lab.state(), &id).is_err());
}

#[tokio::test]
async fn a_stopped_training_finds_its_weights_in_a_moved_models_folder() {
    let lab = Lab::new(IN_TWO_RUNS).await;
    let id = lab.start().unwrap();
    lab.work_and_stop(&id).await;
    let request = || serde_json::from_slice::<serde_json::Value>(&lab.request(&id)).unwrap();
    let before = request();
    let moved = lab.studio.root.path().join("moved");
    std::fs::create_dir(&moved).unwrap();
    lab.move_weights(moved.clone());
    jobs::resume(lab.state(), &id).unwrap();
    lab.work().await;
    let mut expected = before;
    expected["base"] = serde_json::json!(moved);
    assert_eq!(request(), expected);
    assert_eq!(lab.job(&id).status, Status::Done);
}

#[tokio::test]
async fn the_end_of_the_app_lets_the_trainer_save() {
    let lab = Lab::new(IN_TWO_RUNS).await;
    let id = lab.start().unwrap();
    let quit = async {
        while lab.job(&id).phase != Some(jobs::Phase::Train) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        lab.state().begin_shutdown();
    };
    tokio::join!(lab.work(), quit);
    jobs::wait_for_last_checkpoint(lab.state());
    let job = lab.job(&id);
    assert_eq!((job.status, job.checkpoints), (Status::Stopped, vec![40]));
}

#[tokio::test]
async fn nothing_goes_on_by_itself_after_a_restart_of_the_app() {
    let lab = Lab::new(COMPLETE).await;
    let (running, waiting) = (lab.start().unwrap(), lab.start().unwrap());
    let claimed = lab.db().claim_work().unwrap();
    assert!(matches!(claimed, Some(Work::Train(id)) if id == running));
    let orphan = lab.folder("0123456789abcdef0123456789abcdef");
    std::fs::create_dir_all(&orphan).unwrap();

    let reopened = Database::open(&lab.db().root).unwrap();
    for id in [&running, &waiting] {
        assert_eq!(reopened.training_job(id).unwrap().status, Status::Stopped);
    }
    assert!(reopened.claim_work().unwrap().is_none());
    assert!(!orphan.exists());

    jobs::resume(lab.state(), &running).unwrap();
    lab.work().await;
    assert_eq!(lab.job(&running).status, Status::Done);
}

#[tokio::test]
async fn starting_over_drops_the_checkpoints_and_keeps_the_cache() {
    let lab = Lab::new(IN_TWO_RUNS).await;
    let id = lab.start().unwrap();
    lab.work_and_stop(&id).await;
    lab.trainer(&format!(
        r#"
if [ -d "$work/checkpoints" ]; then say '{{"type":"error","code":"checkpoint_mismatch"}}'; exit 1; fi
[ -d "$work/cache" ] || exit 1
{COMPLETE}"#
    ));
    jobs::resume(lab.state(), &id).unwrap();
    lab.work().await;
    let job = lab.job(&id);
    assert_eq!(job.error.unwrap(), "training_error_checkpoint_mismatch");
    assert_eq!((job.checkpoints, job.held_out), (vec![40], vec![(0, 0.9)]));

    jobs::restart(lab.state(), &id).unwrap();
    let job = lab.job(&id);
    assert!(job.checkpoints.is_empty() && job.held_out.is_empty());
    lab.work().await;
    let job = lab.job(&id);
    assert_eq!((job.status, job.checkpoints), (Status::Done, vec![50, 100]));
}

#[tokio::test]
async fn a_second_training_and_new_songs_wait_for_the_first() {
    let lab = Lab::new(IN_TWO_RUNS).await;
    let (first, second) = (lab.start().unwrap(), lab.start().unwrap());
    let watch = async {
        while lab.job(&first).phase != Some(jobs::Phase::Train) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        assert!(lab.state().runtime.enqueue(|| Ok(())).is_ok());
        assert!(lab
            .state()
            .runtime
            .try_begin(OperationKind::Generation)
            .is_err());
        assert_eq!(lab.job(&second).status, Status::Queued);
        let work = lab.db().active_work().unwrap();
        let seen: Vec<_> = work
            .iter()
            .map(|job| (job["id"].as_str().unwrap(), job["status"].as_str().unwrap()))
            .collect();
        assert_eq!(seen, [(first.as_str(), "running"), (&second, "queued")]);
        assert_eq!(work[0]["kind"], "training");
        assert_eq!(work[0]["caption"], "Night songs");
        let shared = lab.db().shared_queue().unwrap();
        assert!(shared["running"].as_array().unwrap().is_empty() && shared["queued"] == 0);
        assert!(lab.state().runtime.progress().is_some());
        assert!(lab.state().runtime.shared_progress().is_none());
        jobs::stop(lab.state(), &first).unwrap();
    };
    tokio::join!(lab.work(), watch);
    assert_eq!(lab.job(&first).status, Status::Stopped);

    assert!(jobs::stop(lab.state(), &second).unwrap());
    assert_eq!(lab.job(&second).status, Status::Stopped);
    assert!(!jobs::stop(lab.state(), &second).unwrap());
    assert!(lab.db().claim_work().unwrap().is_none());
}

#[tokio::test]
async fn a_running_training_protects_itself_and_its_dataset() {
    let lab = Lab::new(IN_TWO_RUNS).await;
    let id = lab.start().unwrap();
    let dataset = &lab.studio.dataset;
    let watch = async {
        while lab.job(&id).phase != Some(jobs::Phase::Train) {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let refused = jobs::delete(lab.state(), &id).await.unwrap_err();
        assert_eq!(refused.to_string(), "training_running");
        let refused = lab.db().delete_training_dataset(dataset);
        assert_eq!(refused.err().unwrap().to_string(), "training_running");
        jobs::stop(lab.state(), &id).unwrap();
    };
    tokio::join!(lab.work(), watch);
    assert!(lab.folder(&id).is_dir());
    jobs::delete(lab.state(), &id).await.unwrap();
    assert!(!lab.folder(&id).exists());

    let other = lab.start().unwrap();
    let unused = lab.db().delete_training_dataset(dataset).unwrap();
    assert_eq!(unused.jobs, [other]);
    assert!(lab.db().claim_work().unwrap().is_none());
}

#[tokio::test]
async fn finished_trainings_appear_among_the_completed_work() {
    let lab = Lab::new(COMPLETE).await;
    lab.trained().await;
    lab.trainer("exit 1");
    lab.trained().await;
    let page = lab.db().completed_work(0).unwrap();
    let jobs = page["jobs"].as_array().unwrap();
    let mut states: Vec<_> = jobs
        .iter()
        .map(|job| job["status"].as_str().unwrap())
        .collect();
    states.sort_unstable();
    assert_eq!(states, ["done", "error"]);
    assert!(jobs.iter().all(|job| job["kind"] == "training"));
}
