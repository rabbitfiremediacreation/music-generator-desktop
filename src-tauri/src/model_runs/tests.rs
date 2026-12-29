use super::{report, summary::summarize, *};
use serde_json::json;

fn hardware(gpu: &str) -> Hardware {
    Hardware {
        ram_bytes: 32 << 30,
        gpu: gpu.into(),
        integrated_gpu: true,
        vram_bytes: None,
        recommended_lm: String::new(),
        vae_chunk: None,
        platform: "windows",
        nvidia_card: false,
        nvidia: None,
        cuda: None,
    }
}

fn selection(synthesis: &str) -> Selection {
    Selection {
        provider: "ace-step".into(),
        synthesis: synthesis.into(),
        language: "lm.gguf".into(),
    }
}

fn record(db: &Database, gpu: &str, seconds: Option<f64>, outcome: Outcome) {
    let params = json!({ "inference_steps": 50 });
    let id = db
        .start_model_run(
            &selection("standard.gguf"),
            &params,
            seconds,
            &hardware(gpu),
        )
        .unwrap();
    db.finish_model_run(id, outcome, Some("vulkan"), Some("dit"), 340.0)
        .unwrap();
}

fn seconds(length: Option<summary::Length>) -> Option<f64> {
    length.and_then(|length| length.duration_seconds)
}

#[test]
fn outcomes_survive_storage_and_follow_the_engine_error() {
    for outcome in Outcome::ALL {
        assert_eq!(Outcome::parse(outcome.as_str()), outcome);
    }
    assert_eq!(Outcome::of(&Ok(())), Outcome::Completed);
    assert_eq!(
        Outcome::of::<()>(&Err(Error::OutOfMemory)),
        Outcome::OutOfMemory
    );
    assert_eq!(
        Outcome::of::<()>(&Err(Error::Cancelled)),
        Outcome::Cancelled
    );
    assert_eq!(
        Outcome::of::<()>(&Err(crate::error::message("broken"))),
        Outcome::Failed
    );
    for (code, outcome) in [
        ("flash_out_of_memory", Outcome::OutOfMemory),
        ("acemusic_cpp_out_of_memory", Outcome::OutOfMemory),
        ("flash_vulkan_timeout", Outcome::Timeout),
    ] {
        assert_eq!(
            Outcome::of::<()>(&Err(crate::error::message(code))),
            outcome
        );
    }
}

#[test]
fn summaries_keep_the_longest_success_and_the_shortest_open_memory_failure() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let current = hardware("Radeon 780M");
    for (length, outcome) in [
        (120.0, Outcome::Completed),
        (60.0, Outcome::Completed),
        (300.0, Outcome::OutOfMemory),
        (240.0, Outcome::OutOfMemory),
        (30.0, Outcome::Failed),
    ] {
        record(&db, &current.gpu, Some(length), outcome);
    }
    let summaries = summarize(&db.model_runs(&current).unwrap());
    assert_eq!(summaries.len(), 1);
    assert_eq!(summaries[0].selection, selection("standard.gguf"));
    assert_eq!(seconds(summaries[0].completed), Some(120.0));
    assert_eq!(seconds(summaries[0].out_of_memory), Some(240.0));

    record(&db, &current.gpu, Some(240.0), Outcome::Completed);
    let summaries = summarize(&db.model_runs(&current).unwrap());
    assert_eq!(seconds(summaries[0].completed), Some(240.0));
    assert_eq!(seconds(summaries[0].out_of_memory), Some(300.0));

    record(&db, &current.gpu, Some(300.0), Outcome::Completed);
    let summaries = summarize(&db.model_runs(&current).unwrap());
    assert_eq!(summaries[0].out_of_memory, None);
}

#[test]
fn unknown_lengths_neither_hide_nor_disprove_known_ones() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let current = hardware("Radeon 780M");
    record(&db, &current.gpu, Some(240.0), Outcome::OutOfMemory);
    record(&db, &current.gpu, None, Outcome::OutOfMemory);
    record(&db, &current.gpu, Some(10.0), Outcome::Completed);
    let summaries = summarize(&db.model_runs(&current).unwrap());
    assert_eq!(seconds(summaries[0].completed), Some(10.0));
    assert_eq!(seconds(summaries[0].out_of_memory), Some(240.0));

    record(&db, &current.gpu, Some(240.0), Outcome::Completed);
    let summaries = summarize(&db.model_runs(&current).unwrap());
    let unknown = summary::Length {
        duration_seconds: None,
    };
    assert_eq!(summaries[0].out_of_memory, Some(unknown));

    record(&db, &current.gpu, None, Outcome::Completed);
    let summaries = summarize(&db.model_runs(&current).unwrap());
    assert_eq!(summaries[0].out_of_memory, None);
}

#[test]
fn runs_from_other_hardware_do_not_count_for_this_computer() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    record(&db, "Old card", Some(60.0), Outcome::Completed);
    assert!(db.model_runs(&hardware("New card")).unwrap().is_empty());
    let smaller = Hardware {
        ram_bytes: 16 << 30,
        ..hardware("Old card")
    };
    assert!(db.model_runs(&smaller).unwrap().is_empty());
}

#[test]
fn a_run_left_open_by_a_crash_is_interrupted_after_restart() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let current = hardware("Radeon 780M");
    db.start_model_run(&selection("standard.gguf"), &json!({}), None, &current)
        .unwrap();
    assert!(db.model_runs(&current).unwrap().is_empty());
    drop(db);

    let db = Database::open(root.path()).unwrap();
    let runs = db.model_runs(&current).unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].outcome, Outcome::Interrupted);
}

#[test]
fn private_song_content_reaches_neither_the_store_nor_the_report() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let current = hardware("Radeon 780M");
    let model = selection("standard.gguf");
    let params = json!({
        "prompt": "SECRET", "caption": "SECRET", "lyrics": "SECRET", "title": "SECRET",
        "reference_audio": "/Users/SECRET/song.wav", "lora": { "id": "SECRET" },
    });
    let id = db
        .start_model_run(&model, &params, Some(60.0), &current)
        .unwrap();
    db.finish_model_run(id, Outcome::Failed, None, Some("dit"), 12.0)
        .unwrap();

    let stored: String = db
        .lock()
        .query_row(
            "SELECT json_array(provider,synthesis,language,app_version,gpu,ram_bytes,duration_seconds,steps,lora,outcome,backend,phase,render_seconds) FROM model_runs",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(!stored.contains("SECRET"), "{stored}");
    let text = report::text(&model, &current, &db.model_runs(&current).unwrap());
    assert!(!text.contains("SECRET"), "{text}");
}

#[test]
fn the_report_names_the_hardware_and_only_the_latest_runs_of_the_model() {
    let root = tempfile::tempdir().unwrap();
    let db = Database::open(root.path()).unwrap();
    let current = hardware("Radeon 780M");
    for length in 1..=6 {
        record(
            &db,
            &current.gpu,
            Some(f64::from(length) * 10.0),
            Outcome::Completed,
        );
    }
    record(&db, &current.gpu, Some(240.0), Outcome::OutOfMemory);
    let runs = db.model_runs(&current).unwrap();
    let text = report::text(&selection("standard.gguf"), &current, &runs);
    assert!(
        text.contains("GPU: Radeon 780M (integrated)\nRAM: 32.0 GiB"),
        "{text}"
    );
    assert!(
        text.contains("- out of memory, phase dit, 240 s song, 50 steps, vulkan, ran for 340 s"),
        "{text}"
    );
    assert_eq!(text.matches("\n- ").count(), 5, "{text}");
    assert!(!text.contains("20 s song"), "{text}");

    let other = report::text(&selection("xl.gguf"), &current, &runs);
    assert!(!other.contains("\n- "), "{other}");
}
