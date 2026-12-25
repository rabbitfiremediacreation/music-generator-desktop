//! A folder with the program, a stand-in for `ace-train` and a request.
use serde_json::{json, Value};
use std::{
    fs::{self, File},
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Child, ChildStdout, Command, Output, Stdio},
    time::{Duration, Instant},
};
use tempfile::TempDir;

const WEIGHTS: [(&str, u64); 3] = [
    ("acestep-v15-sft-BF16.gguf", 4_791_642_016),
    ("vae-BF16.gguf", 337_420_928),
    ("Qwen3-Embedding-0.6B-Q8_0.gguf", 784_144_960),
];

pub struct Lab {
    root: TempDir,
    pub request: Value,
}

/// How a run ended and what it said.
pub struct Run {
    pub code: Option<i32>,
    pub events: Vec<Value>,
}

impl Lab {
    pub fn new(songs: usize, options: Value) -> Self {
        let root = tempfile::tempdir().unwrap();
        let path = |name: &str| root.path().join(name);
        fs::copy(env!("CARGO_BIN_EXE_ace-trainer"), path("ace-trainer")).unwrap();
        fs::copy(
            concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/ace-train"),
            path("ace-train"),
        )
        .unwrap();
        fs::create_dir(path("models")).unwrap();
        for (name, bytes) in WEIGHTS {
            // Sparse, so it takes no space.
            let file = File::create(path("models").join(name)).unwrap();
            file.set_len(bytes).unwrap();
        }
        let items = (0..songs).map(|index| {
            let audio = path(&format!("{index}.wav"));
            write_tone(&audio, 1.0 + index as f64, 0.1);
            json!({"audio": audio, "caption": format!("song {index}")})
        });
        let mut request = json!({
            "base": path("models"), "work": path("work"), "output": path("output"), "trigger": "zq",
            "items": items.collect::<Vec<_>>(),
            "options": {"rank": 32, "alpha": 64, "steps": 10, "learning_rate": 0.0001,
                "batch_size": 1, "seed": 42, "checkpoint_every": 4},
        });
        for (name, value) in options.as_object().unwrap() {
            request["options"][name] = value.clone();
        }
        Self { root, request }
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    pub fn read(&self, name: &str) -> String {
        fs::read_to_string(self.path(name)).unwrap()
    }

    /// Replace functions of the stand-in.
    pub fn behave(&self, script: &str) {
        fs::write(self.path("behavior"), script).unwrap();
    }

    fn command(&self) -> Command {
        fs::write(self.path("request.json"), self.request.to_string()).unwrap();
        let mut command = Command::new(self.path("ace-trainer"));
        command
            .arg("train")
            .arg(self.path("request.json"))
            .env("GGML_BACKEND", "CPU")
            .stderr(Stdio::null());
        command
    }

    pub fn train(&self) -> Run {
        let output = self.command().stdin(Stdio::null()).output().unwrap();
        Run::of(output)
    }

    /// Start a run that a test can stop.
    pub fn start(&self) -> Running {
        let mut child = self
            .command()
            .env("MUSIC_TRAINING_LIFELINE", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        Running {
            child,
            output,
            events: Vec::new(),
        }
    }

    pub fn probe(&self) -> Run {
        let mut command = Command::new(self.path("ace-trainer"));
        Run::of(command.arg("probe").output().unwrap())
    }

    /// Every start of the stand-in with its arguments.
    pub fn calls(&self, command: &str) -> Vec<String> {
        let calls = self.read("calls");
        let calls = calls.lines().filter(|call| call.starts_with(command));
        calls.map(str::to_owned).collect()
    }

    pub fn names(&self, folder: &str) -> Vec<String> {
        let entries = fs::read_dir(self.path(folder)).unwrap();
        let names = entries.map(|entry| entry.unwrap().file_name().into_string().unwrap());
        let mut names: Vec<_> = names.collect();
        names.sort();
        names
    }
}

impl Run {
    fn of(output: Output) -> Self {
        let lines = output.stdout.split(|byte| *byte == b'\n');
        let events = lines.filter(|line| !line.is_empty()).map(parse);
        Self {
            code: output.status.code(),
            events: events.collect(),
        }
    }

    pub fn of_type(&self, kind: &str) -> Vec<&Value> {
        let events = self.events.iter();
        events.filter(|event| event["type"] == kind).collect()
    }

    pub fn checkpoints(&self) -> Vec<u64> {
        let checkpoints = self.of_type("checkpoint").into_iter();
        checkpoints
            .map(|event| event["step"].as_u64().unwrap())
            .collect()
    }

    /// The first state a phase reports.
    pub fn begin(&self, phase: &str) -> &Value {
        self.of_type("progress")
            .into_iter()
            .find(|event| event["phase"] == phase)
            .unwrap()
    }
}

pub struct Running {
    pub child: Child,
    output: BufReader<ChildStdout>,
    events: Vec<Value>,
}

impl Running {
    /// Wait for an event.
    pub fn until(&mut self, expected: impl Fn(&Value) -> bool) {
        loop {
            let mut line = Vec::new();
            assert!(self.output.read_until(b'\n', &mut line).unwrap() > 0);
            self.events.push(parse(&line));
            if expected(self.events.last().unwrap()) {
                return;
            }
        }
    }

    pub fn signal(&self, name: &str) {
        let process = self.child.id().to_string();
        let status = Command::new("kill").args([name, &process]).status();
        assert!(status.unwrap().success());
    }

    /// Close the lifeline, as the app does.
    pub fn let_go(&mut self) {
        drop(self.child.stdin.take());
    }

    pub fn end(mut self) -> Run {
        for line in self.output.split(b'\n') {
            self.events.push(parse(&line.unwrap()));
        }
        Run {
            code: self.child.wait().unwrap().code(),
            events: self.events,
        }
    }
}

fn parse(line: &[u8]) -> Value {
    serde_json::from_slice(line).expect("only events on standard output")
}

pub fn write_tone(path: &Path, seconds: f64, level: f32) {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 8000,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut writer = hound::WavWriter::create(path, spec).unwrap();
    for _ in 0..(seconds * 8000.0) as usize {
        writer.write_sample(level).unwrap();
    }
    writer.finalize().unwrap();
}

/// Wait until a process has ended.
pub fn wait_for_end(process: &str) {
    let since = Instant::now();
    let alive = || {
        let status = Command::new("kill")
            .args(["-0", process])
            .stderr(Stdio::null())
            .status();
        status.unwrap().success()
    };
    while alive() {
        assert!(
            since.elapsed() < Duration::from_secs(10),
            "{process} is still running"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}
