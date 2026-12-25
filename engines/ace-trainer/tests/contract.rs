//! The training protocol of the app, spoken with a stand-in for `ace-train`.
#![cfg(target_os = "macos")]

mod support;

use serde_json::{json, Value};
use std::{fs, os::unix::fs::MetadataExt};
use support::{wait_for_end, write_tone, Lab};

/// Leaves enough time to stop between two songs or steps.
const SLOW: &str = "at_song() { [ $1 = 0 ] || sleep 0.2; }\nat_step() { sleep 0.05; }";

fn trains(step: u64) -> impl Fn(&Value) -> bool {
    move |event| event["phase"] == "train" && event["completed"] == step
}

#[test]
fn a_probe_names_the_base_the_device_and_the_versions() {
    let run = Lab::new(1, json!({})).probe();
    assert_eq!(run.code, Some(0));
    let [probe] = run.events.as_slice() else {
        panic!("{:?}", run.events);
    };
    assert_eq!(probe["type"], "probe");
    assert_eq!(probe["base"], "c410d249e71ea9385a7b586865e65b1473e1098d");
    assert_eq!(probe["device"], "metal");
    assert_eq!(probe["versions"]["ace-train"].as_str().unwrap().len(), 40);
}

#[test]
fn a_training_reports_every_phase_and_ends_with_its_last_step() {
    let lab = Lab::new(3, json!({"batch_size": 2}));
    let run = lab.train();
    assert_eq!(run.code, Some(0), "{:?}", run.events);

    for (phase, total) in [("prepare", 3), ("cache", 3), ("train", 10)] {
        let progress = run.of_type("progress");
        let progress: Vec<_> = progress
            .iter()
            .filter(|event| event["phase"] == phase)
            .collect();
        assert!(progress[0].get("loss").is_none());
        for (completed, event) in progress.iter().enumerate() {
            assert_eq!(
                (&event["completed"], &event["total"]),
                (&json!(completed), &json!(total))
            );
        }
        assert_eq!(progress.len(), total + 1);
        assert_eq!(progress[1].get("loss").is_some(), phase == "train");
    }
    assert_eq!(run.checkpoints(), [4, 8, 10]);
    for event in run.of_type("checkpoint") {
        let folder = format!("work/checkpoints/step-{}", event["step"]);
        assert_eq!(event["folder"], json!(lab.path(&folder)));
        let weights = lab.read(&format!("{folder}/adapter_model.safetensors"));
        assert_eq!(weights.trim(), format!("weights after {}", event["step"]));
    }

    let result = run.events.last().unwrap();
    assert_eq!(result["type"], "result");
    assert_eq!(
        result["weights"],
        json!(lab.path("output/adapter_model.safetensors"))
    );
    assert_eq!(
        result["config"],
        json!(lab.path("output/adapter_config.json"))
    );
    assert!(result["peak_memory_bytes"].as_u64().unwrap() > 0);
    for phase in ["prepare", "cache", "train"] {
        assert!(result["seconds"][phase].as_f64().unwrap() >= 0.0);
    }
    assert_eq!(
        lab.read("output/adapter_model.safetensors").trim(),
        "weights after 10"
    );
    let links = |name: &str| fs::metadata(lab.path(name)).unwrap().nlink();
    assert_eq!(links("output/adapter_model.safetensors"), 2);
    let left = ["fingerprint.json", "step-10", "step-4", "step-8"];
    assert_eq!(lab.names("work/checkpoints"), left);
    assert_eq!(lab.names("work"), ["cache", "checkpoints"]);
}

#[test]
fn an_adapter_names_the_original_model_as_its_base() {
    let lab = Lab::new(1, json!({"steps": 1}));
    lab.train();
    let config: Value = serde_json::from_str(&lab.read("output/adapter_config.json")).unwrap();
    assert_eq!(
        config["base_model_name_or_path"],
        "ACE-Music/acestep-v15-sft"
    );
    assert_eq!(
        config["revision"],
        "c410d249e71ea9385a7b586865e65b1473e1098d"
    );
    assert_eq!(
        (&config["peft_type"], &config["r"]),
        (&json!("LORA"), &json!(32))
    );
}

#[test]
fn the_tensor_api_of_metal_is_always_off() {
    let lab = Lab::new(1, json!({}));
    lab.train();
    let calls = lab.calls("");
    assert_eq!(calls.len(), 4);
    for call in calls {
        assert!(call.contains(" tensor_disable=1 backend=unset "), "{call}");
    }
}

#[test]
fn every_option_reaches_ace_train() {
    let lab = Lab::new(
        12,
        json!({"rank": 16, "alpha": 8, "steps": 13, "learning_rate": 0.0003,
        "batch_size": 1, "seed": 4_294_967_295_u32, "checkpoint_every": 100}),
    );
    lab.train();
    let call = &lab.calls("train-dit")[0];
    for option in [
        "--rank 16",
        "--alpha 8",
        "--lr 0.0003",
        "--grad-accum 1",
        "--batch 1",
        "--seed -1",
        "--epochs 2",
        "--pause-at 13",
        "--loss-weighting none",
        "--no-channel-balance",
        "--no-target-mlp",
        "--target-loss 0",
        "--layers 24",
    ] {
        assert!(call.contains(&format!(" {option} ")), "{option}: {call}");
    }
    assert!(lab.calls("preprocess")[0].contains(" --normalize none "));
}

#[test]
fn songs_are_described_like_in_the_engine() {
    let mut lab = Lab::new(1, json!({"steps": 1}));
    lab.request["items"][0] = json!({"audio": lab.path("0.wav"), "caption": "calm", "lyrics": "[Verse]\nHi",
        "language": "en", "bpm": 92, "key": "A minor"});
    lab.behave(r#"at_song() { cp "$manifest" "$here/manifest"; }"#);
    lab.train();
    let manifest: Value = serde_json::from_str(&lab.read("manifest")).unwrap();
    let song = &manifest["samples"][0];
    let expected = json!({"caption": "zq, calm", "lyrics": "[Verse]\nHi", "language": "en", "bpm": 92,
        "keyscale": "A minor", "duration": 1, "audioPath": lab.path("0.wav"), "outStem": song["outStem"]});
    assert_eq!(song, &expected);
}

#[test]
fn every_error_has_its_code_and_its_song() {
    type Damage = fn(&mut Lab);
    let cases: [(Damage, Value); 12] = [
        (
            |lab| lab.request["options"]["rank"] = json!(0),
            json!({"code": "invalid_request"}),
        ),
        (
            |lab| fs::remove_file(lab.path("models/vae-BF16.gguf")).unwrap(),
            json!({"code": "base_missing"}),
        ),
        (
            |lab| fs::write(lab.path("models/vae-BF16.gguf"), "short").unwrap(),
            json!({"code": "base_mismatch"}),
        ),
        (
            |lab| fs::write(lab.path("1.wav"), "noise").unwrap(),
            json!({"code": "audio_unreadable", "item": 1}),
        ),
        (
            |lab| write_tone(&lab.path("1.wav"), 0.5, 0.1),
            json!({"code": "audio_unreadable", "item": 1}),
        ),
        (
            |lab| write_tone(&lab.path("1.wav"), 2.0, f32::NAN),
            json!({"code": "audio_unreadable", "item": 1}),
        ),
        (
            |lab| write_tone(&lab.path("1.wav"), 601.0, 0.1),
            json!({"code": "audio_too_long", "item": 1}),
        ),
        (
            |lab| {
                lab.behave(r#"at_song() { [ $1 = 1 ] && say '{"type":"song_fail","index":1,"error":"x"}' && exit 1; }"#)
            },
            json!({"code": "training_failed", "item": 1}),
        ),
        (
            |lab| lab.behave("at_song() { kill -9 $$; }"),
            json!({"code": "training_failed"}),
        ),
        (
            |lab| lab.behave("at_step() { fatal vram; }"),
            json!({"code": "out_of_memory"}),
        ),
        (
            |lab| lab.behave("at_step() { [ $1 = 3 ] && fatal numerics; }"),
            json!({"code": "training_diverged"}),
        ),
        (
            |lab| fs::remove_file(lab.path("ace-train")).unwrap(),
            json!({"code": "training_failed"}),
        ),
    ];
    for (damage, mut expected) in cases {
        let mut lab = Lab::new(2, json!({}));
        damage(&mut lab);
        let run = lab.train();
        expected["type"] = json!("error");
        assert_eq!(run.code, Some(1), "{expected}");
        assert_eq!(run.events.last(), Some(&expected));
        assert!(run.of_type("result").is_empty());
    }
}

#[test]
fn a_stop_before_the_first_song_does_nothing() {
    let lab = Lab::new(2, json!({}));
    let mut running = lab.start();
    running.let_go();
    let run = running.end();
    assert_eq!(run.code, Some(143));
    assert!(run.of_type("error").is_empty() && run.checkpoints().is_empty());
}

#[test]
fn a_stop_while_preparing_keeps_the_finished_songs() {
    let lab = Lab::new(3, json!({}));
    lab.behave(SLOW);
    let mut running = lab.start();
    running.until(|event| event["phase"] == "cache" && event["completed"] == 1);
    running.signal("-TERM");
    let run = running.end();
    assert_eq!(run.code, Some(143));
    assert!(run.of_type("error").is_empty());

    let run = lab.train();
    assert_eq!(run.begin("cache")["completed"], 1);
    assert_eq!(run.code, Some(0));
}

#[test]
fn a_stop_before_the_first_step_saves_nothing() {
    let lab = Lab::new(1, json!({}));
    lab.behave("at_step() { sleep 5; }");
    let mut running = lab.start();
    running.until(trains(0));
    running.let_go();
    let run = running.end();
    assert_eq!((run.code, run.checkpoints()), (Some(143), vec![]));
}

#[test]
fn a_stopped_training_goes_on_after_its_last_step() {
    let lab = Lab::new(1, json!({"steps": 40, "checkpoint_every": 20}));
    lab.behave(SLOW);
    let mut running = lab.start();
    running.until(trains(3));
    running.let_go();
    let run = running.end();
    assert_eq!(run.code, Some(143));
    assert!(run.of_type("error").is_empty() && run.of_type("result").is_empty());
    let [step] = run.checkpoints()[..] else {
        panic!("{:?}", run.events);
    };
    assert!((3..20).contains(&step));
    assert!(lab
        .path(&format!("work/checkpoints/state-{step}.bin"))
        .is_file());

    lab.behave("");
    let run = lab.train();
    assert_eq!(
        run.begin("train"),
        &json!({"type": "progress", "phase": "train", "completed": step, "total": 40})
    );
    assert_eq!((run.code, run.checkpoints()), (Some(0), vec![20, 40]));
    assert_eq!(
        lab.read("output/adapter_model.safetensors").trim(),
        "weights after 40"
    );
}

#[test]
fn a_crash_loses_only_the_steps_after_the_last_checkpoint() {
    let lab = Lab::new(1, json!({}));
    lab.behave("at_step() { [ $1 = 7 ] && kill -9 $$; }");
    let run = lab.train();
    assert_eq!((run.code, run.checkpoints()), (Some(1), vec![4]));

    // A checkpoint without its state was not completed.
    fs::create_dir(lab.path("work/checkpoints/step-6")).unwrap();
    for name in ["adapter_model.safetensors", "adapter_config.json"] {
        fs::write(lab.path("work/checkpoints/step-6").join(name), "").unwrap();
    }
    lab.behave("");
    let run = lab.train();
    assert_eq!(run.begin("train")["completed"], 4);
    assert_eq!((run.code, run.checkpoints()), (Some(0), vec![8, 10]));
}

#[test]
fn a_finished_training_only_repeats_its_result() {
    let lab = Lab::new(1, json!({}));
    lab.train();
    fs::remove_dir_all(lab.path("output")).unwrap();
    let run = lab.train();
    assert_eq!((run.code, run.checkpoints()), (Some(0), vec![]));
    assert_eq!(run.begin("train")["completed"], 10);
    assert_eq!(lab.calls("train-dit").len(), 3);
    assert_eq!(
        lab.read("output/adapter_model.safetensors").trim(),
        "weights after 10"
    );
}

#[test]
fn checkpoints_of_another_training_are_refused_and_kept() {
    let mut lab = Lab::new(3, json!({}));
    lab.train();
    lab.request["items"][1]["caption"] = json!("another song");
    let run = lab.train();
    assert_eq!(
        run.events.last(),
        Some(&json!({"type": "error", "code": "checkpoint_mismatch"}))
    );
    assert!(lab.path("work/checkpoints/step-10").is_dir());

    fs::remove_dir_all(lab.path("work/checkpoints")).unwrap();
    let run = lab.train();
    assert_eq!(run.begin("cache")["completed"], 2);
    assert_eq!((run.code, run.checkpoints()), (Some(0), vec![4, 8, 10]));
}

#[test]
fn ace_train_never_outlives_a_killed_trainer() {
    let lab = Lab::new(1, json!({}));
    lab.behave("at_step() { [ $1 = 1 ] || sleep 60; }");
    let mut running = lab.start();
    running.until(trains(1));
    let engine = lab.read("pid");
    running.signal("-KILL");
    wait_for_end(engine.trim());
    assert_eq!(running.end().code, None);
}
