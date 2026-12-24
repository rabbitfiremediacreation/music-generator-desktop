//! Labs runs against a stand-in that speaks the contract of the native Vulkan engine.
//! This binary plays the supervisor and the engine as well; the caption chooses what happens.
use music_generator::{
    engine::process,
    error::Error,
    labs::flash_vulkan::{Check, Engine, EngineRequest, LanguageModel, Permission},
};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

/// Chooses how the stand-in answers a check: `unsuitable`, `silent` or normally.
const CHECK: &str = "ONE_STAND_IN_CHECK";
const UNSUITABLE_REASON: &str = "Vulkan attention is unavailable.";
/// Names the file that the search for graphics cards leaves behind.
const PROBED: &str = "ONE_STAND_IN_PROBED";
const FAST_MODE: &str = "ONE_FLASH_FAST_VULKAN";
const LYRICS: &str = "[verse]\nsecret lyrics";

fn main() {
    if let Some(code) = process::supervise() {
        std::process::exit(code);
    }
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    match arguments.first().map(String::as_str) {
        Some("generate_audio") => std::process::exit(stand_in(&arguments)),
        Some("check") => std::process::exit(stand_in_check(&arguments)),
        Some("--graphics-probe") => std::process::exit(stand_in_probe()),
        _ => {}
    }
    std::env::set_var(FAST_MODE, "1");
    std::env::remove_var("GGML_VK_VISIBLE_DEVICES");
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            a_switch_that_goes_off_during_preparation_prevents_the_start().await;
            a_finished_run_returns_the_song_and_its_facts().await;
            the_chosen_language_model_reaches_the_engine_and_the_report().await;
            failures_are_named_and_leave_nothing_behind().await;
            cancelling_ends_the_engine_and_removes_partial_files().await;
            a_run_that_takes_too_long_is_stopped().await;
            the_graphics_card_is_checked_without_a_model().await;
        });
}

/// Answer like the engine. Unknown arguments or fields fail the run, as in the original.
fn stand_in(arguments: &[String]) -> i32 {
    let [_, draft, model, folder, option, language_model, request, file, output, song] = arguments
    else {
        return 2;
    };
    assert_eq!(
        [draft, model, option, request, output],
        [
            "--draft",
            "--model",
            "--language-model",
            "--request",
            "--output"
        ]
    );
    assert!(!Path::new(song).exists(), "the output must be a new file");
    assert!(
        std::env::var_os(FAST_MODE).is_none(),
        "fast mode distorts lyrics"
    );
    let request: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    let failure = |exit_code: i32, code: &str| {
        let message = format!("Cannot use {folder} for {}", request["caption"]);
        let error = json!({"code": code, "message": message});
        println!("{}", json!({"available": false, "error": error}));
        exit_code
    };
    match request["caption"].as_str().unwrap() {
        "device" => return failure(3, "device_unavailable"),
        "model" => return failure(4, "model_invalid"),
        "inference" => return failure(6, "inference_failed"),
        "crash" => std::process::abort(),
        "hang" => hang(Path::new(folder), Path::new(song)),
        "no answer" => {
            std::fs::write(song, wav(1)).unwrap();
            println!("Song ready");
            return 0;
        }
        "damaged song" => std::fs::write(song, b"RIFF").unwrap(),
        "short song" => std::fs::write(song, wav(1)).unwrap(),
        "endless answer" => {
            std::fs::write(song, wav(2)).unwrap();
            println!("{}{}", success(language_model), " ".repeat(1 << 20));
            return 0;
        }
        "no song" => {}
        _ => {
            let seconds = request["duration_seconds"].as_u64().unwrap() as u32;
            std::fs::write(song, wav(seconds)).unwrap();
        }
    }
    let used: &str = match request["caption"].as_str() {
        Some("other language model") => "lm-int4",
        _ => language_model,
    };
    println!("{}", success(used));
    0
}

/// Finds no card. The file tells the test that the app is still preparing the start.
fn stand_in_probe() -> i32 {
    if let Some(file) = std::env::var_os(PROBED) {
        std::fs::write(file, b"").unwrap();
    }
    1
}

fn stand_in_check(arguments: &[String]) -> i32 {
    assert_eq!(arguments, ["check"]);
    assert!(std::env::var_os(FAST_MODE).is_none());
    match std::env::var(CHECK).as_deref() {
        Ok("unsuitable") => {
            let error = json!({"code": "device_unavailable", "message": UNSUITABLE_REASON});
            println!("{}", json!({"available": false, "error": error}));
            return 3;
        }
        Ok("silent") => {}
        _ => {
            let answer = json!({"available": true, "description": "Radeon Test",
                "device": "Vulkan0", "model_verified": false});
            println!("{answer}");
        }
    }
    0
}

/// Show signs of life until the app ends the process. Like the engine, leave a probe folder next to the song.
fn hang(folder: &Path, song: &Path) {
    std::fs::write(song, b"partial").unwrap();
    let probe = song.with_extension("probe");
    std::fs::create_dir(&probe).unwrap();
    std::fs::write(probe.join("probe"), b"").unwrap();
    for beat in 0..1_200 {
        std::fs::write(folder.join("alive"), beat.to_string()).unwrap();
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn success(language_model: &str) -> Value {
    let graph = json!({"weight_bytes": 5_000, "compute_bytes": 700, "cpu_compute_bytes": 0,
        "vulkan_nodes": 900, "cpu_nodes": 2, "cpu_operations": {"MAP_CUSTOM": 2}});
    json!({"operation": "generate_audio", "status": "draft", "revision": "24af",
        "device": "Vulkan0", "driver": "Radeon Test", "mode": "text",
        "language_model": language_model,
        "audio_graphs": {"dit": graph, "decoder": graph}, "music_tokens": 50,
        "seconds": {"language": 1.5, "dit": 2.0, "decoder": 0.5, "prepare": 0.25, "total": 4.25},
        "peak_working_set_bytes": 1_234, "attribution": "ACE Music https://acemusic.ai"})
}

/// Stereo float audio with the extended format chunk the engine writes.
fn wav(seconds: u32) -> Vec<u8> {
    let data = seconds * 48_000 * 8;
    let mut wav = Vec::from(*b"RIFF");
    wav.extend((50 + data).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(18u32.to_le_bytes());
    for value in [3u16, 2] {
        wav.extend(value.to_le_bytes());
    }
    wav.extend(48_000u32.to_le_bytes());
    wav.extend(384_000u32.to_le_bytes());
    for value in [8u16, 32, 0] {
        wav.extend(value.to_le_bytes());
    }
    wav.extend(b"fact\x04\0\0\0");
    wav.extend((seconds * 48_000).to_le_bytes());
    wav.extend(b"data");
    wav.extend(data.to_le_bytes());
    wav.resize(58 + data as usize, 0);
    wav
}

struct Studio {
    data: tempfile::TempDir,
    models: tempfile::TempDir,
    program: PathBuf,
    language_model: LanguageModel,
    timeout: Duration,
    permission: Permission<'static>,
}

impl Studio {
    fn new() -> Self {
        Self {
            data: tempfile::tempdir().unwrap(),
            models: tempfile::tempdir().unwrap(),
            program: std::env::current_exe().unwrap(),
            language_model: LanguageModel::Bf16,
            timeout: Duration::from_secs(60),
            permission: &|| Ok(()),
        }
    }

    async fn run(
        &self,
        caption: &str,
        cancel: &CancellationToken,
    ) -> Result<(Vec<u8>, Value), Error> {
        let request = json!({"lyrics": LYRICS, "instrumental": false, "duration": 2, "seed": 7,
            "flash": {"language": "en", "bpm": 90}});
        let request = serde_json::from_value(request).unwrap();
        let engine = Engine {
            executable: &self.program,
            revision: "c0ffee",
            model_folder: self.models.path(),
            language_model: self.language_model,
            data_root: self.data.path(),
            timeout: self.timeout,
            permission: self.permission,
        };
        let request = EngineRequest::new(&request, caption)?;
        engine.run(&request, cancel, |_| {}).await
    }

    async fn check(&self, cancel: &CancellationToken) -> Result<(), Error> {
        let check = Check {
            executable: &self.program,
            revision: "c0ffee",
            data_root: self.data.path(),
            permission: self.permission,
        };
        check.run(cancel).await
    }

    fn report(&self) -> Value {
        let file = self.data.path().join("logs/flash-vulkan-report.json");
        serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap()
    }

    fn engine_started(&self) -> bool {
        self.data.path().join("logs/flash-vulkan.log").exists()
    }

    /// Only logs and the report stay, and the report never tells what the song is about.
    fn assert_clean(&self, caption: &str) {
        let left: Vec<_> = std::fs::read_dir(self.data.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(left, ["logs"], "{caption}");
        let report = self.report().to_string();
        for private in [
            "secret",
            caption,
            self.data.path().to_str().unwrap(),
            self.models.path().to_str().unwrap(),
        ] {
            assert!(!report.contains(private), "{private} in {report}");
        }
    }
}

/// Runs first, because the app looks for graphics cards only once, and only if the user picked none.
async fn a_switch_that_goes_off_during_preparation_prevents_the_start() {
    let folder = tempfile::tempdir().unwrap();
    std::env::set_var(PROBED, folder.path().join("probed"));
    let studio = Studio {
        permission: &|| match std::env::var_os(PROBED) {
            Some(file) if Path::new(&file).exists() => {
                Err(Error::Message("flash_vulkan_disabled".into()))
            }
            _ => Ok(()),
        },
        ..Studio::new()
    };
    let cancel = CancellationToken::new();
    let song = studio.run("song", &cancel).await.unwrap_err();
    let check = studio.check(&cancel).await.unwrap_err();
    std::env::remove_var(PROBED);
    for refused in [song, check] {
        assert_eq!(refused.to_string(), "flash_vulkan_disabled");
    }
    assert!(!studio.engine_started());
}

async fn a_finished_run_returns_the_song_and_its_facts() {
    let studio = Studio::new();
    let caption = "a private description";
    let (audio, metadata) = studio
        .run(caption, &CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(audio, wav(2));
    assert_eq!(metadata["runtime_revision"], "c0ffee");
    assert!(
        metadata["flash"].is_null(),
        "renditions and retakes need the official service"
    );
    let report = studio.report();
    assert_eq!(report["result"], "ok");
    assert_eq!(report["exit_code"], 0);
    assert_eq!(report["engine_revision"], "c0ffee");
    assert_eq!(report["operation"], "generate_audio");
    assert_eq!(report["requested_seconds"], 2);
    assert_eq!(report["vocals"], true);
    let measurements = &report["measurements"];
    assert_eq!(report["engine_graphics_card"], "Radeon Test");
    assert_eq!(measurements["seconds"]["dit"], 2.0);
    assert_eq!(measurements["audio_graphs"]["dit"]["weight_bytes"], 5_000);
    assert_eq!(measurements["peak_working_set_bytes"], 1_234);
    studio.assert_clean(caption);
}

/// The stand-in answers with the language model it was told to use.
async fn the_chosen_language_model_reaches_the_engine_and_the_report() {
    for (language_model, name) in [
        (LanguageModel::Bf16, "lm"),
        (LanguageModel::Int8, "lm-int8"),
        (LanguageModel::Int4, "lm-int4"),
    ] {
        let studio = Studio {
            language_model,
            ..Studio::new()
        };
        let cancel = CancellationToken::new();
        let (_, metadata) = studio.run("a private song", &cancel).await.unwrap();
        assert_eq!(metadata["language_model"], name);
        assert_eq!(studio.report()["language_model"], name);
        studio.run("model", &cancel).await.unwrap_err();
        assert_eq!(studio.report()["language_model"], name, "also on failure");
    }
}

async fn failures_are_named_and_leave_nothing_behind() {
    for (caption, code) in [
        ("device", "flash_vulkan_device_unavailable"),
        ("model", "flash_vulkan_model_invalid"),
        ("inference", "flash_vulkan_inference_failed"),
        ("crash", "flash_vulkan_crashed"),
        ("no answer", "flash_vulkan_invalid_answer"),
        ("no song", "flash_vulkan_invalid_answer"),
        ("damaged song", "flash_vulkan_invalid_answer"),
        ("short song", "flash_vulkan_invalid_answer"),
        ("endless answer", "flash_vulkan_invalid_answer"),
        ("other language model", "flash_vulkan_invalid_answer"),
    ] {
        let studio = Studio::new();
        let error = studio
            .run(caption, &CancellationToken::new())
            .await
            .unwrap_err();
        assert_eq!(error.to_string(), code, "{caption}");
        let report = studio.report();
        assert_eq!(report["result"], code);
        assert_eq!(report["measurements"], Value::Null);
        let answered = caption.ends_with(" song") || caption == "other language model";
        let card = answered.then_some("Radeon Test");
        assert_eq!(report["engine_graphics_card"], json!(card), "{caption}");
        let message = (caption == "device").then_some("Cannot use [...]");
        assert_eq!(report["engine_message"], json!(message), "{caption}");
    }
    let missing = Studio {
        program: "missing-engine".into(),
        ..Studio::new()
    };
    assert!(missing
        .run("song", &CancellationToken::new())
        .await
        .is_err());
    missing.assert_clean("song");
}

async fn cancelling_ends_the_engine_and_removes_partial_files() {
    let studio = Studio::new();
    let cancel = CancellationToken::new();
    let alive = studio.models.path().join("alive");
    let stop = async {
        while !alive.is_file() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        cancel.cancel();
    };
    let (result, ()) = tokio::join!(studio.run("hang", &cancel), stop);
    assert!(matches!(result, Err(Error::Cancelled)));
    assert_stopped(&alive).await;
    assert_eq!(studio.report()["result"], "cancelled");
    studio.assert_clean("hang");

    let again = studio.run("song", &cancel).await;
    assert!(matches!(again, Err(Error::Cancelled)));
}

async fn a_run_that_takes_too_long_is_stopped() {
    let studio = Studio {
        timeout: Duration::from_secs(1),
        ..Studio::new()
    };
    let result = studio.run("hang", &CancellationToken::new()).await;
    assert!(matches!(result, Err(Error::Message(code)) if code == "flash_vulkan_timeout"));
    assert_stopped(&studio.models.path().join("alive")).await;
    assert_eq!(studio.report()["result"], "flash_vulkan_timeout");
    studio.assert_clean("hang");
}

/// A living stand-in would change the file every 50 milliseconds.
async fn assert_stopped(alive: &Path) {
    let last = std::fs::read(alive).unwrap();
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(std::fs::read(alive).unwrap(), last);
}

async fn the_graphics_card_is_checked_without_a_model() {
    let studio = Studio::new();
    let cancel = CancellationToken::new();
    studio.check(&cancel).await.unwrap();
    assert_eq!(studio.report()["result"], "ok");
    assert_eq!(studio.report()["engine_graphics_card"], "Radeon Test");

    std::env::set_var(CHECK, "silent");
    let silent = studio.check(&cancel).await.unwrap_err();
    assert_eq!(silent.to_string(), "flash_vulkan_invalid_answer");

    std::env::set_var(CHECK, "unsuitable");
    let refused = studio.check(&cancel).await;
    std::env::remove_var(CHECK);
    let code = "flash_vulkan_device_unavailable";
    assert_eq!(refused.unwrap_err().to_string(), code);
    let report = studio.report();
    assert_eq!(report["operation"], "check");
    assert_eq!(report["result"], code);
    assert_eq!(report["exit_code"], 3);
    assert_eq!(report["engine_message"], UNSUITABLE_REASON);
    assert_eq!(report["engine_revision"], "c0ffee");
    assert_eq!(report["requested_seconds"], Value::Null);
    assert_eq!(report["language_model"], Value::Null);
    for known in [
        "app_version",
        "app_revision",
        "system_graphics_cards",
        "system",
    ] {
        assert!(!report[known].as_str().unwrap().is_empty(), "{known}");
    }
    studio.assert_clean("a private description");

    let studio = Studio::new();
    cancel.cancel();
    let cancelled = studio.check(&cancel).await;
    assert!(matches!(cancelled, Err(Error::Cancelled)));
    assert!(!studio.engine_started());
}
