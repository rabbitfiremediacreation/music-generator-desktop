//! Runs the program of a trainer and listens to its events. The protocol is described in
//! `docs/lora-training/README.md`.
use super::Phase;
use crate::{
    engine::process::{model_access, probe_command},
    error::Result,
    training::trainer::Installation,
};
use serde::Deserialize;
use std::{
    fs::File,
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_util::sync::CancellationToken;

/// The exit code after a stop. There is neither a result nor an error then.
const STOPPED: i32 = 143;
/// The longest time to finish the current step and save it. Only then is the program killed.
const SAVING: Duration = Duration::from_secs(120);

#[derive(Debug, Deserialize)]
pub(super) struct Failure {
    pub code: String,
    /// The position of the clip in the request.
    pub item: Option<usize>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Adapter {
    pub weights: PathBuf,
    pub config: PathBuf,
    pub peak_memory_bytes: Option<u64>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Event {
    Progress(Progress),
    Checkpoint(Checkpoint),
    HeldOut(HeldOut),
    Result(Adapter),
    Error(Failure),
}

#[derive(Debug, Deserialize)]
pub(super) struct Progress {
    pub phase: Phase,
    pub completed: u32,
    pub total: u32,
    pub loss: Option<f64>,
}

#[derive(Debug, Deserialize)]
pub(super) struct Checkpoint {
    pub step: u32,
    pub folder: PathBuf,
}

/// The loss of the recordings that are not trained. Step 0 is the model without the adapter.
#[derive(Debug, Deserialize)]
pub(super) struct HeldOut {
    pub step: u32,
    pub loss: f64,
}

/// Hears what happens before the end.
pub(super) trait Listener {
    fn progress(&mut self, progress: Progress);
    fn checkpoint(&mut self, checkpoint: Checkpoint);
    fn held_out(&mut self, held_out: HeldOut);
}

pub(super) enum Outcome {
    Trained(Adapter),
    Stopped,
    Failed(Failure),
}

/// Train until the program ends. A stop closes its stdin, and it saves a checkpoint before it
/// leaves. The same happens on its own if the app dies.
pub(super) async fn train(
    installation: &Installation,
    request: &Path,
    log: File,
    stop: &CancellationToken,
    listener: &mut impl Listener,
) -> Result<Outcome> {
    // Not below the supervisor, which would kill the trainer once its input is closed. It has to
    // save its last step first.
    let mut command = probe_command(&installation.program)?;
    command
        .envs(model_access(Some(&installation.base))?)
        .arg("train")
        .arg(request)
        .env("MUSIC_TRAINING_LIFELINE", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(log)
        .kill_on_drop(true);
    #[cfg(windows)]
    command.creation_flags(0x08000000);
    let mut child = command.spawn()?;
    let lifeline = child.stdin.take();
    let stdout = child.stdout.take().expect("piped stdout");
    let (mut adapter, mut failure) = (None, None);
    let listen = async {
        let mut lines = BufReader::new(stdout).split(b'\n');
        while let Some(line) = lines.next_segment().await? {
            match serde_json::from_slice(&line) {
                Ok(Event::Progress(progress)) => listener.progress(progress),
                Ok(Event::Checkpoint(checkpoint)) => listener.checkpoint(checkpoint),
                Ok(Event::HeldOut(held_out)) => listener.held_out(held_out),
                Ok(Event::Result(result)) => adapter = Some(result),
                Ok(Event::Error(error)) => failure = Some(error),
                Err(_) => {}
            }
        }
        child.wait().await
    };
    let overdue = async {
        stop.cancelled().await;
        drop(lifeline);
        tokio::time::sleep(SAVING).await;
    };
    let status = tokio::select! {
        status = listen => Some(status?),
        () = overdue => None,
    };
    let Some(status) = status else {
        child.kill().await?;
        return Ok(Outcome::Stopped);
    };
    Ok(match (failure, adapter) {
        (Some(failure), _) => Outcome::Failed(failure),
        (None, Some(adapter)) if status.success() => Outcome::Trained(adapter),
        _ if stop.is_cancelled() || status.code() == Some(STOPPED) => Outcome::Stopped,
        _ => Outcome::Failed(Failure {
            code: "training_failed".into(),
            item: None,
        }),
    })
}
