//! The whole way from clips to a comparison by ear, with the real programs and weights.
use super::*;
use crate::{
    catalog::Selection,
    training::{
        checks,
        comparison::{self, Request, Sample},
        take_over::take_over,
        trainer,
    },
};
use tokio_util::sync::CancellationToken;

/// Between two checkpoints lie more steps than a fast trainer takes while the app does not look:
/// it writes the progress down once a second.
const EVERY: u32 = 100;
const STEPS: u32 = 2 * EVERY;
const PATIENCE: Duration = Duration::from_secs(900);

/// An app with its worker, a dataset of tones and the programs and weights of the environment.
struct App {
    state: Arc<AppState>,
    dataset: String,
    _root: TempDir,
}

impl App {
    async fn new(trainer: &Trainer, selection: Selection) -> Self {
        let folder = |name: &str| PathBuf::from(std::env::var_os(name).expect(name));
        let studio = Studio::ready(4, 8).await;
        let held_out = RecordingChange {
            split: Some(Split::HeldOut),
            ..Default::default()
        };
        let recording = &studio.dataset().recordings[0].id;
        studio
            .db()
            .update_training_recording(recording, &held_out)
            .unwrap();
        let mut settings = studio.db().settings().unwrap();
        settings.models_dir = folder("MUSIC_TRAINING_QA_MODELS").to_str().unwrap().into();
        settings.setup_complete = true;
        settings.expert_mode = true;
        selection.apply(&mut settings).unwrap();
        studio.db().save_settings(&settings).unwrap();
        let Studio {
            mut state,
            dataset,
            root,
        } = studio;
        state.resources = folder("MUSIC_TRAINING_QA_RESOURCES");
        let cancel = CancellationToken::new();
        let catalog = crate::catalog::catalog();
        crate::catalog::install_profile(&catalog, &state.db, &selection, &cancel, |_| {})
            .await
            .unwrap();
        trainer::download(&state, trainer, &cancel, |_| {})
            .await
            .unwrap();
        state.restore_setup().unwrap();
        let state = Arc::new(state);
        let app = tauri::test::mock_app();
        tokio::spawn(crate::jobs::worker(state.clone(), app.handle().clone()));
        Self {
            state,
            dataset,
            _root: root,
        }
    }

    fn start(&self, trainer: &Trainer) -> String {
        let options = Options {
            steps: STEPS,
            checkpoint_every: EVERY,
            ..Length::Short.options(trainer, 3)
        };
        let dataset = self.state.db.training_dataset(&self.dataset).unwrap();
        let check = checks::new_training(&self.state, trainer, &options, &dataset).unwrap();
        assert!(check.problems.is_empty(), "{check:?}");
        jobs::start(&self.state, &self.dataset, trainer.id, &options).unwrap()
    }

    async fn until(&self, id: &str, ready: impl Fn(&Job) -> bool) -> Job {
        let wait = async {
            loop {
                let job = self.state.db.training_job(id).unwrap();
                assert_eq!(job.error, None);
                if ready(&job) {
                    return job;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        };
        tokio::time::timeout(PATIENCE, wait).await.unwrap()
    }

    async fn trained(&self, id: &str) -> Job {
        let job = self.until(id, |job| job.status == Status::Done).await;
        println!("{job:#?}");
        job
    }

    fn weights(&self, id: &str, step: u32) -> Vec<u8> {
        let folder = jobs::adapter(&self.state.db, id, Some(step)).unwrap();
        std::fs::read(folder.join("adapter_model.safetensors")).unwrap()
    }

    /// Wait for all samples and return them with their audio.
    async fn heard(&self, id: &str) -> Vec<(Sample, Vec<u8>)> {
        let finished = |job: &Job| {
            let errors: Vec<_> = job
                .samples
                .iter()
                .flat_map(|sample| &sample.error)
                .collect();
            assert!(errors.is_empty(), "{errors:?}");
            job.samples.iter().all(|sample| sample.status == "done")
        };
        let samples = self.until(id, finished).await.samples;
        let audio = |sample: &Sample| {
            let (job, file) = self.state.db.sample_file(&sample.id).unwrap();
            std::fs::read(comparison::folder(&self.state, &job).join(file)).unwrap()
        };
        samples
            .into_iter()
            .map(|sample| (sample.clone(), audio(&sample)))
            .collect()
    }

    /// Let the worker make a finished sample once more.
    fn repeat(&self, sample: &Sample) {
        let sql = "UPDATE training_samples SET status='queued' WHERE id=?1";
        let queue = || Ok(self.state.db.lock().execute(sql, [&sample.id])?);
        assert_eq!(self.state.runtime.enqueue(queue).unwrap(), 1);
    }
}

/// A stopped and continued training ends with the same bits as an uninterrupted one and measures
/// the same values for held out clips. Its adapter is accepted, changes the music, and leaves no
/// trace in the music without it.
async fn go_the_whole_way(trainer: &str, synthesis: &str) {
    let trainer = trainer::find(trainer).unwrap();
    let selection = Selection {
        provider: trainer.provider.into(),
        synthesis: synthesis.into(),
        language: "acestep-5Hz-lm-0.6B-Q8_0.gguf".into(),
    };
    let app = App::new(trainer, selection).await;
    let whole = app.start(trainer);
    let job = app.trained(&whole).await;
    assert_eq!(job.checkpoints, [EVERY, STEPS]);
    let measured: Vec<u32> = job.held_out.iter().map(|(step, _)| *step).collect();
    assert_eq!(measured, [0, EVERY, STEPS]);
    assert!(job.peak_memory_bytes.unwrap() > 0);

    let parts = app.start(trainer);
    app.until(&parts, |job| job.completed > EVERY).await;
    assert!(jobs::stop(&app.state, &parts).unwrap());
    let stopped = app.until(&parts, |job| job.status == Status::Stopped).await;
    let last = *stopped.checkpoints.last().unwrap();
    assert!(
        (EVERY + 1..STEPS).contains(&last),
        "{:?}",
        stopped.checkpoints
    );
    jobs::resume(&app.state, &parts).unwrap();
    let mut held_out = app.trained(&parts).await.held_out;
    held_out.retain(|(step, _)| *step != last);
    assert_eq!(held_out, job.held_out);
    for step in [EVERY, STEPS] {
        assert!(app.weights(&whole, step) == app.weights(&parts, step));
    }

    let adapter = take_over(&app.state, &whole, STEPS, "Tones").await.unwrap();
    println!("taken over as {}", adapter.id());
    let shown = serde_json::to_value(&adapter).unwrap();
    assert_eq!(shown["base"], trainer.family);
    let request = Request {
        steps: vec![STEPS],
        strength: 1.0,
        neutral: "calm piano".into(),
    };
    comparison::start(&app.state, &whole, &request)
        .await
        .unwrap();
    let first = app.heard(&whole).await;
    assert_eq!(first.len(), 4);
    app.repeat(&first[0].0);
    let again = app.heard(&whole).await;
    assert!(first[0].1 == again[0].1, "the adapter left a trace");
    assert!(first[0].1 != first[1].1, "the adapter was not heard");
    assert!(first[2].1 != first[3].1, "the adapter was not heard");
}

#[tokio::test]
#[ignore = "requires the engines of the app and the weights, see docs/lora-training/auftraege.md"]
async fn ace_step_trains_stops_goes_on_and_is_heard() {
    go_the_whole_way("ace-step", "acestep-v15-sft-Q8_0.gguf").await;
}

#[tokio::test]
#[ignore = "requires the engines of the app and the weights, see docs/lora-training/auftraege.md"]
async fn ace_step_xl_trains_stops_goes_on_and_is_heard() {
    go_the_whole_way("ace-step-xl", "acestep-v15-xl-sft-Q4_K_M.gguf").await;
}
