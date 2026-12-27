//! YuE2 jobs against a stand-in for `yue-plan` and `yue-synth`, which this test binary plays.
use music_generator::{engine::yue2, error::Error, types::Settings};
use serde_json::{json, Value};
use std::{
    fs::OpenOptions,
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

const LYRICS: &str = "[Verse]\nsecret lyrics";
const SCORE: &str = "X:1\nM:4/4\nL:1/16\nK:C\nV: Vocal\nC16|\nV: Ins\nE16|";

/// Behave like a YuE2 engine if the command line is meant for one, and return its exit code.
pub fn stand_in() -> Option<i32> {
    let arguments: Vec<_> = std::env::args().skip(1).collect();
    let value = |name: &str| {
        let index = arguments.iter().position(|argument| argument == name)?;
        arguments.get(index + 1).map(PathBuf::from)
    };
    let file = value("--request")?;
    let Ok(request) = read_request(&file) else {
        eprintln!("[Request] ERROR: cannot read {}", file.display());
        return Some(1);
    };
    let output = value("--out")?;
    if value("--vae").is_none() {
        std::fs::write(output, SCORE).unwrap();
        return Some(0);
    }
    let style = request["style"].as_str().unwrap();
    if style.contains("failure") {
        return Some(1);
    }
    if style.contains("endless") {
        std::fs::write(value("--model")?, b"started").unwrap();
        std::thread::sleep(Duration::from_secs(60));
    }
    std::fs::write(value("--score")?, SCORE).unwrap();
    std::fs::write(output, stereo_second()).unwrap();
    Some(0)
}

/// Read a request like the engines do. Their `fopen_s` lets others read the file meanwhile, but
/// Windows refuses it while anybody has the file open for writing.
fn read_request(path: &Path) -> std::io::Result<Value> {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 1;
        options.share_mode(FILE_SHARE_READ);
    }
    let mut request = Vec::new();
    options.open(path)?.read_to_end(&mut request)?;
    Ok(serde_json::from_slice(&request)?)
}

/// One silent second in the format of the engine.
fn stereo_second() -> Vec<u8> {
    let data = 48_000u32 * 4;
    let mut wav = Vec::from(*b"RIFF");
    wav.extend((36 + data).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
    wav.extend(48_000u32.to_le_bytes());
    wav.extend(data.to_le_bytes());
    wav.extend(b"\x04\0\x10\0data");
    wav.extend(data.to_le_bytes());
    wav.resize(44 + data as usize, 0);
    wav
}

/// A data folder with both engines beside each other.
struct Studio(tempfile::TempDir);

impl Studio {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        for name in ["synth-stand-in", "yue-plan"] {
            let engine = root
                .path()
                .join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
            std::fs::copy(std::env::current_exe().unwrap(), engine).unwrap();
        }
        Self(root)
    }

    /// The stand-in for the model file. An endless job writes to it once it has started.
    fn model(&self) -> PathBuf {
        self.0.path().join("model.gguf")
    }

    async fn generate(
        &self,
        caption: &str,
        instrumental: bool,
    ) -> Result<(Vec<u8>, String, Value), Error> {
        let settings = Settings {
            models_dir: self.0.path().to_string_lossy().into(),
            synthesis_model: "model.gguf".into(),
            timeout_minutes: 3.0,
            ..Settings::default()
        };
        let params = json!({"caption": caption, "lyrics": LYRICS, "instrumental": instrumental,
            "duration": 10, "seed": 7});
        let executable = format!("synth-stand-in{}", std::env::consts::EXE_SUFFIX);
        let cancel = CancellationToken::new();
        yue2::generate(
            &self.0.path().join(executable),
            "cpu",
            self.0.path(),
            &settings,
            &params,
            &cancel,
            |_| {
                if self.model().is_file() {
                    cancel.cancel();
                }
            },
        )
        .await
    }

    fn log(&self, name: &str) -> String {
        std::fs::read_to_string(self.0.path().join("logs").join(name)).unwrap_or_default()
    }

    /// Requests hold lyrics, so no work folder may outlive its job.
    fn assert_nothing_left(&self) {
        for entry in self.0.path().read_dir().unwrap() {
            let name = entry.unwrap().file_name().into_string().unwrap();
            assert!(!name.starts_with("music-job-"), "{name} was left behind");
        }
    }
}

/// Both engines can read their request, and it disappears however the job ends.
pub async fn verify_requests() {
    #[cfg(windows)]
    a_request_open_for_writing_cannot_be_read();
    a_song_with_lyrics_is_rendered().await;
    // macOS loads `yue-plan` as a signed plug-in, which this binary cannot stand in for.
    #[cfg(not(target_os = "macos"))]
    an_instrumental_is_planned_and_rendered().await;
    a_failed_or_cancelled_job_leaves_no_request().await;
}

/// Without this refusal the jobs below would also pass with a request that is still open.
#[cfg(windows)]
fn a_request_open_for_writing_cannot_be_read() {
    let mut request = tempfile::NamedTempFile::new().unwrap();
    std::io::Write::write_all(&mut request, b"{}").unwrap();
    assert!(read_request(request.path()).is_err());
    assert!(read_request(&request.into_temp_path()).is_ok());
}

async fn a_song_with_lyrics_is_rendered() {
    let studio = Studio::new();
    let result = studio.generate("soul", false).await;
    let (audio, _, facts) =
        result.unwrap_or_else(|error| panic!("{error} {}", studio.log("yue-synth.log")));
    assert_eq!(audio, stereo_second());
    assert_eq!(facts["planned_score"], SCORE);
    assert!(facts["abc"].is_null());
    studio.assert_nothing_left();
}

#[cfg(not(target_os = "macos"))]
async fn an_instrumental_is_planned_and_rendered() {
    let studio = Studio::new();
    let result = studio.generate("soul", true).await;
    let (_, _, facts) = result.unwrap_or_else(|error| {
        let logs = ["yue-plan.log", "yue-synth.log"].map(|name| studio.log(name));
        panic!("{error} {logs:?}")
    });
    assert!(facts["abc"].as_str().unwrap().contains("V: Ins"));
    assert!(facts["planned_score"].is_null());
    studio.assert_nothing_left();
}

async fn a_failed_or_cancelled_job_leaves_no_request() {
    let studio = Studio::new();
    assert!(studio.generate("failure", false).await.is_err());
    studio.assert_nothing_left();
    let cancelled = studio.generate("endless", false).await;
    assert!(studio.model().is_file());
    assert!(matches!(cancelled, Err(Error::Cancelled)));
    studio.assert_nothing_left();
}
