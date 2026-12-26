//! Taking checkpoints over and comparing them by ear.
use super::*;
use crate::{
    catalog::Selection,
    lora::fixtures,
    training::{
        comparison::{self, Prompt, Request},
        take_over::take_over,
    },
};
use serde_json::Value;

/// A finished Stable Audio 3 training with two checkpoints, whose model is installed.
struct Room {
    lab: Lab,
    job: String,
    models: PathBuf,
}

impl Room {
    async fn new() -> Self {
        let lab = Lab::new(COMPLETE).await;
        let models = lab.studio.root.path().join("models");
        let mut settings = lab.db().settings().unwrap();
        settings.models_dir = models.to_string_lossy().into();
        lab.db().save_settings(&settings).unwrap();
        fixtures::install_stable_audio(&models);
        let dataset = &lab.studio.dataset;
        let trainer = "stable-audio-3";
        let job = jobs::start(lab.state(), dataset, trainer, &options()).unwrap();
        lab.work().await;
        for step in [50, 100] {
            let folder = jobs::adapter(lab.db(), &job, Some(step)).unwrap();
            fixtures::stable_audio(step).write(&folder);
        }
        Self { lab, job, models }
    }

    fn hold_out(&self, caption: &str) {
        let recording = &self.lab.studio.dataset().recordings[0];
        let change = RecordingChange {
            split: Some(Split::HeldOut),
            ..Default::default()
        };
        let db = self.lab.db();
        db.update_training_recording(&recording.id, &change)
            .unwrap();
        self.lab.studio.caption(&recording.clips[0].id, caption);
    }

    async fn compare(&self, steps: &[u32]) -> Result<()> {
        let request = Request {
            steps: steps.into(),
            strength: 0.8,
            neutral: "calm piano".into(),
        };
        let selection = Selection {
            provider: "stable-audio-3".into(),
            synthesis: "stable-audio-3-small-music-f16".into(),
            language: String::new(),
        };
        let job = self.lab.job(&self.job);
        comparison::enqueue(self.lab.state(), &job, &request, selection).await
    }

    async fn take(&self, step: u32, name: &str) -> Result<String> {
        let adapter = take_over(self.lab.state(), &self.job, step, name).await?;
        Ok(adapter.id().into())
    }

    fn offered(&self) -> Vec<String> {
        fixtures::offered(&self.lab.db().root, &self.models)
    }

    fn hidden(&self) -> usize {
        let kept = fixtures::kept(&self.models);
        kept.iter().filter(|(_, _, offered)| !offered).count()
    }

    fn params(&self) -> Vec<Value> {
        self.lab.db().pending_song_params().unwrap()
    }

    /// Let the worker take the next sample.
    fn claim(&self) -> String {
        match self.lab.db().claim_work().unwrap() {
            Some(Work::Sample(id)) => id,
            _ => panic!("no sample was waiting"),
        }
    }

    /// Finish the next sample with some audio.
    fn finish(&self) -> PathBuf {
        let id = self.claim();
        let folder = self.lab.folder(&self.job).join("samples");
        std::fs::create_dir_all(&folder).unwrap();
        let file = format!("{id}.wav");
        std::fs::write(folder.join(&file), "audio").unwrap();
        assert!(self.lab.db().finish_sample(&id, &file).unwrap());
        comparison::clean_up(self.lab.state());
        folder.join(file)
    }

    fn statuses(&self) -> Vec<String> {
        let samples = self.lab.job(&self.job).samples;
        samples.into_iter().map(|sample| sample.status).collect()
    }
}

#[tokio::test]
async fn a_taken_over_checkpoint_and_its_training_do_not_depend_on_each_other() {
    let room = Room::new().await;
    let id = room.take(100, "Night songs").await.unwrap();
    assert_eq!(room.take(100, "Once more").await.unwrap(), id);
    assert_eq!(room.offered(), ["Night songs"]);
    let earlier = room.take(50, "Night songs 50").await.unwrap();
    assert_ne!(earlier, id);

    std::fs::remove_dir_all(room.models.join("loras").join(&earlier)).unwrap();
    assert!(jobs::adapter(room.lab.db(), &room.job, Some(50)).is_ok());
    jobs::delete(room.lab.state(), &room.job).await.unwrap();
    assert_eq!(room.offered(), ["Night songs"]);
    assert!(room.take(100, "Gone").await.is_err());
}

#[tokio::test]
async fn a_comparison_changes_nothing_but_the_adapter() {
    let room = Room::new().await;
    room.hold_out("slow waltz");
    room.compare(&[100, 50, 50]).await.unwrap();
    let samples = room.lab.job(&room.job).samples;
    let made: Vec<_> = samples
        .iter()
        .map(|sample| (sample.prompt, sample.step, sample.strength))
        .collect();
    let of = |prompt| {
        [
            (prompt, None, None),
            (prompt, Some(50), Some(0.8)),
            (prompt, Some(100), Some(0.8)),
        ]
    };
    assert_eq!(made, [of(Prompt::HeldOut), of(Prompt::Neutral)].concat());
    assert_eq!(samples[0].caption, "slow waltz");
    assert_eq!(samples[3].caption, "calm piano");

    let params = room.params();
    assert!(params.iter().all(|item| item["seed"] == params[0]["seed"]));
    let plain = |item: &Value| {
        let mut item = item.clone();
        let fields = item.as_object_mut().unwrap();
        fields.remove("lora");
        fields.remove("lora_adapter");
        item
    };
    for prompt in params.chunks(3) {
        assert!(prompt.iter().all(|item| plain(item) == plain(&prompt[0])));
        assert_ne!(prompt[1]["lora"]["id"], prompt[2]["lora"]["id"]);
    }
}

#[tokio::test]
async fn a_comparison_stays_out_of_the_library_and_of_shared_queues() {
    let room = Room::new().await;
    room.compare(&[50]).await.unwrap();
    assert!(room.offered().is_empty());
    assert_eq!(room.hidden(), 1);
    let db = room.lab.db();
    let work = db.active_work().unwrap();
    assert_eq!(work.len(), 2);
    assert!(work.iter().all(|item| item["kind"] == "comparison"));
    assert_eq!(db.shared_queue().unwrap()["queued"], 0);
    assert!(db.busy().unwrap());
    room.finish();
    room.finish();
    assert_eq!(db.queue().unwrap()["library"]["count"], 0);
    assert_eq!(
        db.completed_work(0).unwrap()["jobs"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(room.hidden(), 0);
}

#[tokio::test]
async fn a_song_cannot_use_a_hidden_checkpoint() {
    let room = Room::new().await;
    room.compare(&[50]).await.unwrap();
    let params = room.params().pop().unwrap();
    let request = crate::types::GenerateRequest {
        model_selection: serde_json::from_value(params["model_selection"].clone()).unwrap(),
        prompt: "piano".into(),
        duration: 10.0,
        lora: serde_json::from_value(params["lora"].clone()).unwrap(),
        ..Default::default()
    };
    let refused = room.lab.db().enqueue(&request).unwrap_err();
    assert_eq!(refused.to_string(), "lora_missing");
    room.take(50, "Mine").await.unwrap();
    assert!(room.lab.db().enqueue(&request).is_ok());
}

#[tokio::test]
async fn an_interrupted_comparison_goes_on_after_a_restart() {
    let room = Room::new().await;
    room.compare(&[50]).await.unwrap();
    let running = room.claim();
    let reopened = Database::open(&room.lab.db().root).unwrap();
    assert_eq!(room.statuses(), ["queued", "queued"]);
    assert_eq!(room.hidden(), 1);
    assert!(matches!(reopened.claim_work().unwrap(), Some(Work::Sample(id)) if id == running));

    let con = reopened.lock();
    con.execute("DELETE FROM training_samples", []).unwrap();
    drop(con);
    Database::open(&room.lab.db().root).unwrap();
    assert_eq!(room.hidden(), 0);
}

#[tokio::test]
async fn stopping_replacing_and_deleting_leave_nothing_behind() {
    let room = Room::new().await;
    room.compare(&[50]).await.unwrap();
    let old = room.finish();
    let waiting = room.lab.job(&room.job).samples[1].id.clone();
    comparison::stop(room.lab.state(), &[waiting]).unwrap();
    assert_eq!(room.statuses(), ["done", "cancelled"]);
    assert_eq!(room.hidden(), 0);

    room.compare(&[50, 100]).await.unwrap();
    assert!(!old.exists());
    assert_eq!(room.statuses(), ["queued"; 3]);
    let audio = room.finish();
    comparison::delete(room.lab.state(), &room.job).unwrap();
    assert!(room.statuses().is_empty() && !audio.exists());
    assert_eq!(room.hidden(), 0);

    room.compare(&[100]).await.unwrap();
    jobs::delete(room.lab.state(), &room.job).await.unwrap();
    assert!(!room.lab.folder(&room.job).exists());
    assert_eq!(room.hidden(), 0);
    assert!(room.lab.db().claim_work().unwrap().is_none());
}

#[tokio::test]
async fn deleting_the_comparison_stops_the_piece_that_is_being_made() {
    let room = Room::new().await;
    room.compare(&[50]).await.unwrap();
    let runtime = &room.lab.state().runtime;
    let operation = runtime.begin(OperationKind::Generation).await.unwrap();
    let id = room.claim();
    operation.start_private(&id);
    operation.report(crate::engine::progress::Progress::new("synth"), 40);
    assert!(runtime.progress().is_some() && runtime.shared_progress().is_none());
    comparison::delete(room.lab.state(), &room.job).unwrap();
    assert!(operation.cancellation().is_cancelled());
    assert!(!room.lab.db().finish_sample(&id, "late.wav").unwrap());
}

#[tokio::test]
async fn a_failed_start_removes_its_checkpoints_and_keeps_the_old_comparison() {
    let room = Room::new().await;
    room.compare(&[50]).await.unwrap();
    room.finish();
    room.finish();
    for (steps, error) in [
        (vec![], "training_comparison_steps"),
        (vec![1, 2, 3, 4], "training_comparison_steps"),
        (vec![100, 7], "training_adapter_missing"),
    ] {
        let refused = room.compare(&steps).await.unwrap_err();
        assert_eq!(refused.to_string(), error);
        assert_eq!(room.hidden(), 0);
    }
    assert_eq!(room.statuses(), ["done", "done"]);
    let request = Request {
        steps: vec![50],
        strength: 1.0,
        neutral: "piano".into(),
    };
    let missing = comparison::start(room.lab.state(), &room.job, &request).await;
    assert_eq!(
        missing.unwrap_err().to_string(),
        "training_comparison_model"
    );
}
