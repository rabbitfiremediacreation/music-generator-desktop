//! Labs runs against a stand-in that behaves like `am-synth` of acemusic.cpp.
//! This binary plays the supervisor and the engine as well; the caption chooses what happens.
use music_generator::{
    engine::{process, progress::Progress},
    error::Error,
    labs::acemusic_cpp::{Check, Engine, EngineRequest, Permission, Quantization},
};
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};
use tokio_util::sync::CancellationToken;

/// Names the only backends the stand-in finds. The default is a card and the processor.
const BACKENDS: &str = "STAND_IN_BACKENDS";
/// Ends the stand-in with another code, or as a crash, after it listed its backends.
const ENDING: &str = "STAND_IN_ENDING";
const FULL_PRECISION: [&str; 5] = [
    "GGML_VK_DISABLE_F16",
    "GGML_VK_DISABLE_COOPMAT",
    "GGML_VK_DISABLE_COOPMAT2",
    "GGML_VK_DISABLE_COOPMAT2_DECODE_VECTOR",
    "GGML_VK_DISABLE_INTEGER_DOT_PRODUCT",
];
const LYRICS: &str = "[verse]\nsecret lyrics";
const MODEL_FOLDER: &str = "ace-music-flash-gguf/ecafd84bdfeb";

fn main() {
    if let Some(code) = process::supervise() {
        std::process::exit(code);
    }
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    match arguments.first().map(String::as_str) {
        Some("--device") => std::process::exit(stand_in(&arguments)),
        Some("--graphics-probe") => std::process::exit(1),
        _ => {}
    }
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .unwrap()
        .block_on(async {
            a_missing_permission_prevents_the_start().await;
            a_finished_run_returns_the_song_and_its_facts().await;
            quantization_and_low_vram_reach_the_engine().await;
            failures_are_named_and_leave_nothing_behind().await;
            cancelling_ends_the_engine_and_removes_partial_files().await;
            a_run_that_takes_too_long_is_stopped().await;
            the_graphics_card_is_checked_without_a_model().await;
            a_check_that_ends_unexpectedly_fails().await;
            a_song_never_moves_to_the_processor().await;
        });
}

/// The value behind an argument, as the engine reads its command line.
fn value<'a>(arguments: &'a [String], name: &str) -> &'a str {
    let index = arguments.iter().position(|argument| argument == name);
    &arguments[index.unwrap_or_else(|| panic!("{name} is missing")) + 1]
}

/// Every start, also a check, has to add up in full precision.
fn stand_in(arguments: &[String]) -> i32 {
    for name in FULL_PRECISION {
        if std::env::var_os(name).is_none() {
            eprintln!("{name} is missing");
            return 9;
        }
    }
    println!("{LYRICS} {arguments:?}");
    let backends = std::env::var(BACKENDS).unwrap_or("Vulkan0 CPU".into());
    if backends == "crash" {
        std::process::abort();
    }
    let device = value(arguments, "--device");
    if !backends.split(' ').any(|backend| backend == device) {
        eprintln!("--device {device} not found. Available: {backends}");
        return match std::env::var(ENDING).as_deref() {
            Ok("crash") => std::process::abort(),
            Ok(code) => code.parse().unwrap(),
            Err(_) => 1,
        };
    }
    render(arguments)
}

fn render(arguments: &[String]) -> i32 {
    let request = std::fs::read(value(arguments, "--request")).unwrap();
    let request: Value = serde_json::from_slice(&request).unwrap();
    let (song, model) = (value(arguments, "--out"), value(arguments, "--lm"));
    let seconds = request["duration"].as_u64().unwrap() as u32;
    assert_eq!(request["output_format"], "wav32");
    eprintln!("[Request] Parsed {}", value(arguments, "--request"));
    eprintln!("[BPE] WARNING: unknown token 'secret'");
    match request["caption"].as_str().unwrap() {
        "model" => {
            eprintln!("[GGUF] Cannot open {model}");
            return 1;
        }
        "memory" => {
            eprintln!("ggml_gallocr_reserve_n_impl: failed to allocate Vulkan0 buffer of size 9");
            return 1;
        }
        "error" => return 1,
        "crash" => std::process::abort(),
        "hang" => hang(model, song),
        "no song" => return 0,
        "damaged song" => {
            std::fs::write(song, b"RIFF").unwrap();
            return 0;
        }
        "long song" => {
            std::fs::write(song, wav(seconds + 1)).unwrap();
            return 0;
        }
        "early end" => std::fs::write(song, wav(seconds - 1)).unwrap(),
        _ => std::fs::write(song, wav(seconds)).unwrap(),
    }
    eprintln!("[Load] LM backend: Vulkan0 (CPU threads: 4)");
    eprintln!("[LM] Music: 125 tokens over 1 songs, 125 steps, 2.5 s (20.0 ms/step)");
    eprintln!("[Render] Window: frames 0 to 125, last, 1500 ms");
    eprintln!("[WAV] Wrote {song}");
    std::fs::write(Path::new(song).with_extension("json"), LYRICS).unwrap();
    // What the test wants to know about this start lies beside the model files.
    let files = ["--lm", "--dit", "--decoder"].map(|name| value(arguments, name));
    let low_vram = arguments.contains(&"--low-vram".into());
    let facts = json!({"request": request, "low_vram": low_vram, "files": files});
    let folder = Path::new(model).parent().unwrap();
    std::fs::write(folder.join("facts.json"), facts.to_string()).unwrap();
    0
}

/// Show signs of life until the app ends the process.
fn hang(model: &str, song: &str) {
    std::fs::write(song, b"partial").unwrap();
    eprintln!("[LM] Music step 100");
    let alive = Path::new(model).with_file_name("alive");
    for beat in 0..1_200 {
        std::fs::write(&alive, beat.to_string()).unwrap();
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Stereo float audio with the plain header the engine writes.
fn wav(seconds: u32) -> Vec<u8> {
    let data = seconds * 48_000 * 8;
    let mut wav = Vec::from(*b"RIFF");
    wav.extend((36 + data).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    for value in [3u16, 2] {
        wav.extend(value.to_le_bytes());
    }
    wav.extend(48_000u32.to_le_bytes());
    wav.extend(384_000u32.to_le_bytes());
    for value in [8u16, 32] {
        wav.extend(value.to_le_bytes());
    }
    wav.extend(b"data");
    wav.extend(data.to_le_bytes());
    wav.resize(44 + data as usize, 0);
    wav
}

struct Studio {
    data: tempfile::TempDir,
    models: tempfile::TempDir,
    program: PathBuf,
    quantization: Quantization,
    low_vram: bool,
    timeout: Duration,
    permission: Permission<'static>,
    progress: Mutex<Vec<Progress>>,
}

impl Studio {
    fn new() -> Self {
        let models = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(models.path().join(MODEL_FOLDER)).unwrap();
        Self {
            data: tempfile::tempdir().unwrap(),
            models,
            program: std::env::current_exe().unwrap(),
            quantization: Quantization::Q8,
            low_vram: false,
            timeout: Duration::from_secs(60),
            permission: &|| Ok(()),
            progress: Mutex::default(),
        }
    }

    async fn run(
        &self,
        caption: &str,
        cancel: &CancellationToken,
    ) -> Result<(Vec<u8>, Value), Error> {
        let request = json!({"lyrics": LYRICS, "instrumental": false, "duration": 5, "seed": 7,
            "acemusic_cpp": {"low_vram": self.low_vram}, "flash": {"language": "en", "bpm": 90}});
        let request = serde_json::from_value(request).unwrap();
        let engine = Engine {
            executable: &self.program,
            revision: "c0ffee",
            models_dir: self.models.path(),
            quantization: self.quantization,
            data_root: self.data.path(),
            timeout: self.timeout,
            permission: self.permission,
        };
        let request = EngineRequest::new(&request, caption)?;
        let progress = |progress| self.progress.lock().unwrap().push(progress);
        engine.run(&request, cancel, progress).await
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

    fn model_file(&self, name: &str) -> PathBuf {
        self.models.path().join(MODEL_FOLDER).join(name)
    }

    /// How the stand-in was started.
    fn facts(&self) -> Value {
        serde_json::from_slice(&std::fs::read(self.model_file("facts.json")).unwrap()).unwrap()
    }

    fn report(&self) -> Value {
        let file = self.data.path().join("logs/acemusic-cpp-report.json");
        serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap()
    }

    fn log(&self) -> String {
        std::fs::read_to_string(self.data.path().join("logs/acemusic-cpp.log")).unwrap_or_default()
    }

    /// Only log and report stay, and neither tells what the song is about or where files are.
    fn assert_clean(&self, caption: &str) {
        let left: Vec<_> = std::fs::read_dir(self.data.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(left, ["logs"], "{caption}");
        let kept = format!("{}\n{}", self.report(), self.log());
        for private in [
            "secret",
            caption,
            self.data.path().to_str().unwrap(),
            self.models.path().to_str().unwrap(),
        ] {
            assert!(!kept.contains(private), "{private} in {kept}");
        }
    }
}

async fn a_missing_permission_prevents_the_start() {
    let studio = Studio {
        permission: &|| Err(Error::Message("acemusic_cpp_disabled".into())),
        ..Studio::new()
    };
    let cancel = CancellationToken::new();
    let song = studio.run("a private song", &cancel).await.unwrap_err();
    let check = studio.check(&cancel).await.unwrap_err();
    for refused in [song, check] {
        assert_eq!(refused.to_string(), "acemusic_cpp_disabled");
    }
    assert!(!studio.data.path().join("logs/acemusic-cpp.log").exists());
}

async fn a_finished_run_returns_the_song_and_its_facts() {
    let studio = Studio::new();
    let caption = "a private description";
    let (audio, metadata) = studio
        .run(caption, &CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(audio, wav(5));
    assert_eq!(metadata["runtime"], "acemusic.cpp");
    assert_eq!(metadata["runtime_revision"], "c0ffee");
    assert_eq!(metadata["quantization"], "Q8_0");
    assert_eq!(metadata["low_vram"], false);
    assert!(
        metadata["flash"].is_null(),
        "renditions and retakes need the official service"
    );
    let request = &studio.facts()["request"];
    assert_eq!(request["lyrics"], LYRICS);
    assert_eq!(request["language"], "en");
    assert_eq!([&request["seed"], &request["lm_seed"]], [&json!(7); 2]);

    let report = studio.report();
    assert_eq!(report["result"], "ok");
    assert_eq!(report["exit_code"], 0);
    assert_eq!(report["requested_seconds"], 5);
    assert_eq!(report["vocals"], true);
    assert_eq!(report["quantization"], "Q8_0");
    assert_eq!(report["engine_revision"], "c0ffee");
    let measurements = &report["measurements"];
    assert_eq!(measurements["backends"]["LM"], "Vulkan0");
    assert_eq!(measurements["music_code_seconds"], 2.5);
    assert_eq!(measurements["dit_seconds"], 1.5);
    assert!(studio.log().contains("[Render] Window: frames 0 to 125"));
    studio.assert_clean(caption);

    let (audio, _) = studio
        .run("early end", &CancellationToken::new())
        .await
        .unwrap();
    assert_eq!(audio, wav(4), "the model may end a song early");
}

async fn quantization_and_low_vram_reach_the_engine() {
    for (quantization, low_vram, name) in [
        (Quantization::Q8, true, "Q8_0"),
        (Quantization::Bf16, false, "BF16"),
        (Quantization::Q6, false, "Q6_K"),
        (Quantization::Q5, true, "Q5_K_M"),
    ] {
        let studio = Studio {
            quantization,
            low_vram,
            ..Studio::new()
        };
        let (_, metadata) = studio
            .run("a private song", &CancellationToken::new())
            .await
            .unwrap();
        assert_eq!(metadata["quantization"], name);
        assert_eq!(metadata["low_vram"], low_vram);
        let facts = studio.facts();
        assert_eq!(facts["low_vram"], low_vram);
        let files = [
            format!("lm-{name}"),
            format!("dit-{name}"),
            "decoder-F32".into(),
        ]
        .map(|part| studio.model_file(&format!("ACE-Music-V1-Flash-{part}.gguf")));
        for (index, file) in files.iter().enumerate() {
            let given = facts["files"][index].as_str().unwrap();
            assert_eq!(Path::new(given), file);
        }
    }
}

async fn failures_are_named_and_leave_nothing_behind() {
    for (caption, reason, message) in [
        ("model", "model_invalid", Some("[GGUF] Cannot open [...]")),
        (
            "memory",
            "out_of_memory",
            Some("ggml_gallocr_reserve_n_impl: failed to allocate Vulkan0 buffer of size 9"),
        ),
        ("error", "inference_failed", None),
        ("crash", "inference_failed", None),
        ("no song", "invalid_answer", None),
        ("damaged song", "invalid_answer", None),
        ("long song", "invalid_answer", None),
    ] {
        let studio = Studio::new();
        let error = studio
            .run(caption, &CancellationToken::new())
            .await
            .unwrap_err();
        let code = format!("acemusic_cpp_{reason}");
        assert_eq!(error.to_string(), code, "{caption}");
        let report = studio.report();
        assert_eq!(report["result"], code);
        assert_eq!(report["engine_message"], json!(message), "{caption}");
        assert_eq!(std::fs::read_dir(studio.data.path()).unwrap().count(), 1);
    }
    let missing = Studio {
        program: "missing-engine".into(),
        ..Studio::new()
    };
    let cancel = CancellationToken::new();
    assert!(missing.run("a private song", &cancel).await.is_err());
    missing.assert_clean("a private song");
}

async fn cancelling_ends_the_engine_and_removes_partial_files() {
    let studio = Studio::new();
    let cancel = CancellationToken::new();
    let alive = studio.model_file("alive");
    let writing = || {
        let progress = studio.progress.lock().unwrap();
        progress.iter().any(|progress| progress.phase == "lm")
    };
    let stop = async {
        while !alive.is_file() || !writing() {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        cancel.cancel();
    };
    let (result, ()) = tokio::join!(studio.run("hang", &cancel), stop);
    assert!(matches!(result, Err(Error::Cancelled)));
    let last = studio.progress.lock().unwrap().last().unwrap().clone();
    assert_eq!((last.step, last.total_steps), (Some(100), Some(125)));
    assert_stopped(&alive).await;
    assert_eq!(studio.report()["result"], "cancelled");
    studio.assert_clean("hang");

    let again = studio.run("a private song", &cancel).await;
    assert!(matches!(again, Err(Error::Cancelled)));
}

async fn a_run_that_takes_too_long_is_stopped() {
    let studio = Studio {
        timeout: Duration::from_secs(1),
        ..Studio::new()
    };
    let result = studio.run("hang", &CancellationToken::new()).await;
    assert_eq!(result.unwrap_err().to_string(), "acemusic_cpp_timeout");
    assert_stopped(&studio.model_file("alive")).await;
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
    let report = studio.report();
    assert_eq!(report["operation"], "check");
    assert_eq!(report["result"], "ok");
    assert_eq!(report["devices"], json!(["Vulkan0", "CPU"]));

    for (backends, listed) in [("CPU", json!(["CPU"])), ("crash", Value::Null)] {
        std::env::set_var(BACKENDS, backends);
        let refused = studio.check(&cancel).await;
        std::env::remove_var(BACKENDS);
        let code = "acemusic_cpp_device_unavailable";
        assert_eq!(refused.unwrap_err().to_string(), code);
        let report = studio.report();
        assert_eq!(report["result"], code);
        assert_eq!(report["devices"], listed);
        assert_eq!(report["requested_seconds"], Value::Null);
    }
    studio.assert_clean("a private description");

    cancel.cancel();
    let cancelled = studio.check(&cancel).await;
    assert!(matches!(cancelled, Err(Error::Cancelled)));
}

async fn a_check_that_ends_unexpectedly_fails() {
    let studio = Studio::new();
    for ending in ["3", "crash"] {
        std::env::set_var(ENDING, ending);
        let refused = studio.check(&CancellationToken::new()).await;
        std::env::remove_var(ENDING);
        let code = "acemusic_cpp_inference_failed";
        assert_eq!(refused.unwrap_err().to_string(), code, "{ending}");
        let report = studio.report();
        assert_eq!(report["result"], code);
        assert_eq!(report["devices"], json!(["Vulkan0", "CPU"]));
    }
}

async fn a_song_never_moves_to_the_processor() {
    let studio = Studio::new();
    std::env::set_var(BACKENDS, "CPU");
    let refused = studio
        .run("a private song", &CancellationToken::new())
        .await;
    std::env::remove_var(BACKENDS);
    let code = "acemusic_cpp_device_unavailable";
    assert_eq!(refused.unwrap_err().to_string(), code);
    studio.assert_clean("a private song");
}
