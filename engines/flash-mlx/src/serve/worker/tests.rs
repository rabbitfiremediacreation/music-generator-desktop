use super::*;
use crate::serve::{session::Setup, store::Store};
use serde_json::json;
use std::{
    collections::HashMap, fs::OpenOptions, io::Write, process::Command, sync::mpsc::channel,
};

/// A worker without any model files.
fn worker(low_vram: bool, lora: Option<Source>) -> Worker {
    Worker {
        models: "missing".into(),
        bits: 4,
        lora,
        dit_precision: DitPrecision::default(),
        low_vram,
        readiness: Arc::default(),
    }
}

/// The readiness the app reads after it woke the service.
fn woken(worker: Worker) -> &'static str {
    let readiness = worker.readiness.clone();
    let (jobs, queue) = channel();
    jobs.send(Job::Wake).unwrap();
    drop(jobs);
    worker.run(queue);
    readiness.name()
}

fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("flash-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn low_vram_loads_no_models_until_a_song_needs_them() {
    assert_eq!(woken(worker(false, None)), "failed");
    assert_eq!(woken(worker(true, None)), "ready");
}

#[test]
fn low_vram_still_reports_an_unusable_lora_at_the_start() {
    let folder = folder("worker-lora");
    let file = folder.join("lora.safetensors");
    std::fs::write(&file, b"no tensors").unwrap();
    let lora = Source::open(file, 1.0).unwrap();
    assert_eq!(woken(worker(true, Some(lora))), "failed");
    std::fs::remove_dir_all(folder).unwrap();
}

/// A song whose music is written, but not rendered.
fn written(store: &Store) -> Arc<Session> {
    let request = serde_json::from_value(json!({"caption": "Warm jazz", "seed": 7})).unwrap();
    let session = store.create(request, Setup::default()).unwrap();
    session.planned(json!({"duration": 1.0})).unwrap();
    let mut state = State::default();
    (state.complete, state.music) = (true, vec![1; 25]);
    session.checkpoint(&state).unwrap();
    session
}

/// The smallest tokenizer file with every token the engine looks up.
fn tokenizer() -> String {
    let names = ["<unk>", "<|endoftext|>", "<|im_end|>", "</think>"];
    let music = (0..32768).map(|code| format!("<|{code:05}|>"));
    let names = names.into_iter().map(str::to_owned).chain(music);
    let vocab: HashMap<_, _> = names.zip(0..).collect();
    let model = json!({"type": "WordLevel", "vocab": vocab, "unk_token": "<unk>"});
    json!({"version": "1.0", "added_tokens": [], "model": model}).to_string()
}

/// Turn the tokenizer file of `worker` into a pipe that asks for `wish` once it is read, so
/// that the wish always falls between the start of the song and the next load.
fn ask_while_encoding(worker: &Worker, session: &Arc<Session>, wish: Wish) {
    let pipe = worker.language_model().join("tokenizer.json");
    std::fs::create_dir_all(worker.language_model()).unwrap();
    assert!(Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .unwrap()
        .success());
    let session = session.clone();
    std::thread::spawn(move || {
        let mut reader = OpenOptions::new().write(true).open(pipe).unwrap();
        session.ask(wish).unwrap();
        reader.write_all(tokenizer().as_bytes()).unwrap();
    });
}

#[test]
fn low_vram_renders_written_music_without_the_language_model() {
    let folder = folder("worker-written");
    let session = written(&Store::open(folder.clone()).unwrap());
    let worker = worker(true, None);
    let error = worker.song(&mut Models::default(), &session).unwrap_err();
    assert!(format!("{error:#}").contains("tokenizer.json"), "{error:#}");
    assert_eq!(worker.readiness.name(), "cold");
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn a_song_interrupted_after_its_music_loads_nothing_more_and_keeps_the_music() {
    for (wish, status) in [(Wish::Pause, Status::Paused), (Wish::Stop, Status::Stopped)] {
        let folder = folder(&format!("worker-{wish:?}"));
        let session = written(&Store::open(folder.clone()).unwrap());
        let worker = Worker {
            models: folder.join("models"),
            ..worker(true, None)
        };
        ask_while_encoding(&worker, &session, wish);
        worker.song(&mut Models::default(), &session).unwrap();
        let saved = Store::open(folder.clone()).unwrap();
        let (record, _) = saved.get(&session.id).unwrap().snapshot();
        assert_eq!(record.status, status);
        assert!(record.state.complete);
        assert_eq!(record.state.music, vec![1; 25]);
        std::fs::remove_dir_all(folder).unwrap();
    }
}
