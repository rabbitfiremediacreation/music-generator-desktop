//! Runs `ace-train` and listens to its events.
use crate::{failure::Code, memory, stop::Stop};
use serde::Deserialize;
use std::{
    ffi::{OsStr, OsString},
    io::{self, BufRead, BufReader},
    path::{Path, PathBuf},
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver, RecvTimeoutError},
    time::Duration,
};

const PROGRAM: &str = if cfg!(windows) {
    "ace-train.exe"
} else {
    "ace-train"
};
/// How often a waiting run looks for a stop.
const PATIENCE: Duration = Duration::from_millis(50);

/// The `ace-train` next to this program. It ends by itself once its standard input is closed, so
/// it never outlives this program. In the app its host takes care of that, see
/// `src-tauri/src/engine/process/plugin.rs`.
pub struct Engine {
    program: PathBuf,
    host: Option<PathBuf>,
}

impl Engine {
    /// A program that can be started directly.
    pub fn beside(program: &Path) -> Self {
        Self {
            program: program.with_file_name(PROGRAM),
            host: None,
        }
    }

    /// A plug-in that the app's helper has to load, like this one.
    pub fn hosted(plugin: &Path) -> io::Result<Self> {
        Ok(Self {
            host: Some(std::env::current_exe()?),
            ..Self::beside(plugin)
        })
    }

    /// Without the tensor API of Metal. On an M5 it rounds weights to half precision, which bends
    /// the gradients by 9 % without any visible sign, see `docs/lora-training/ace-step.md`.
    fn command(&self) -> Command {
        let mut command = match &self.host {
            Some(host) => {
                let mut command = Command::new(host);
                command.arg("--supervise-engine-plugin").arg(&self.program);
                command
            }
            None => Command::new(&self.program),
        };
        command
            .env("GGML_METAL_TENSOR_DISABLE", "1")
            .env_remove("GGML_BACKEND")
            .stdin(Stdio::piped());
        command
    }

    pub fn start(&self, arguments: &[impl AsRef<OsStr>]) -> io::Result<Process> {
        let mut child = self
            .command()
            .args(arguments)
            .stdout(Stdio::piped())
            .spawn()?;
        let lifeline = child.stdin.take();
        let messages = listen(child.stdout.take().expect("piped stdout"));
        Ok(Process {
            child,
            _lifeline: lifeline,
            messages,
            peak: None,
            told: false,
        })
    }

    /// Whether the program starts at all.
    pub fn check(&self) -> io::Result<()> {
        let mut child = self
            .command()
            .arg("--help")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()?;
        let lifeline = child.stdin.take();
        let status = child.wait()?;
        drop(lifeline);
        match status.success() {
            true => Ok(()),
            false => Err(io::Error::other(format!("ace-train --help: {status}"))),
        }
    }
}

/// The pinned source of `ace-train`.
pub fn revision() -> String {
    #[derive(Deserialize)]
    struct Pin {
        revision: String,
    }
    let pin = include_str!("../../../models/ace-train-runtime.json");
    serde_json::from_str::<Pin>(pin)
        .expect("the pin is part of this program")
        .revision
}

/// The events of `ace-train` that matter here.
#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Message {
    SongDone {
        index: usize,
    },
    SongFail {
        index: usize,
    },
    SongSkip {
        index: usize,
    },
    Step {
        step: u32,
        loss: f64,
    },
    /// The exact state of a step was written, and the program ends.
    Pause {
        step: u32,
        path: PathBuf,
        state: PathBuf,
    },
    Fatal {
        #[serde(default)]
        reason: String,
    },
    #[serde(other)]
    Other,
}

fn listen(output: impl io::Read + Send + 'static) -> Receiver<Message> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(output).split(b'\n').map_while(Result::ok) {
            let Ok(message) = serde_json::from_slice(&line) else {
                continue;
            };
            if sender.send(message).is_err() {
                break;
            }
        }
    });
    receiver
}

/// What a reason of `ace-train` means in the training protocol.
pub fn code(reason: &str) -> Code {
    match reason {
        "vram" => Code::OutOfMemory,
        "numerics" => Code::TrainingDiverged,
        _ => Code::TrainingFailed,
    }
}

pub enum Happening {
    Message(Message),
    /// The app wants to stop. This is told once.
    Stop,
    End,
}

/// A running `ace-train`. Dropping it ends the program.
pub struct Process {
    child: Child,
    _lifeline: Option<ChildStdin>,
    messages: Receiver<Message>,
    peak: Option<u64>,
    told: bool,
}

impl Process {
    pub fn next(&mut self, stop: &Stop) -> Happening {
        loop {
            if stop.requested() && !self.told {
                self.told = true;
                return Happening::Stop;
            }
            match self.messages.recv_timeout(PATIENCE) {
                Ok(message) => {
                    self.peak = self.peak.max(memory::peak(self.child.id()));
                    return Happening::Message(message);
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return Happening::End,
            }
        }
    }

    /// The highest memory footprint in bytes up to the last message.
    pub fn peak(&self) -> Option<u64> {
        self.peak
    }

    /// Wait for the end after the last message, so that all its files are closed.
    pub fn finish(mut self) -> io::Result<()> {
        self.child.wait().map(|_| ())
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Write an option with its value.
pub fn option(name: &str, value: impl AsRef<OsStr>) -> [OsString; 2] {
    [name.into(), value.as_ref().to_owned()]
}
