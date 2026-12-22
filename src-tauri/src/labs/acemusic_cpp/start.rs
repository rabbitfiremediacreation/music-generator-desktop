use super::{
    super::{
        call::{Call, Permission},
        LabsEngine,
    },
    output::Output,
    stages::Stages,
};
use crate::{engine::progress::Progress, error::Result};
use std::{
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

/// The first Vulkan card. The app chooses which one the engine sees. Without a card the engine
/// refuses this name instead of moving on to the processor.
pub(super) const DEVICE: &str = "Vulkan0";

/// Keeps the engine from adding up in half precision, which distorts lyrics. The engine only looks whether
/// a variable exists. The app sets all of them for every start, and no setting turns them off.
const FULL_PRECISION: [&str; 5] = [
    "GGML_VK_DISABLE_F16",
    "GGML_VK_DISABLE_COOPMAT",
    "GGML_VK_DISABLE_COOPMAT2",
    "GGML_VK_DISABLE_COOPMAT2_DECODE_VECTOR",
    "GGML_VK_DISABLE_INTEGER_DOT_PRODUCT",
];

/// One start of the engine, which tells everything on its error output.
pub(super) struct Start<'a> {
    pub executable: &'a Path,
    pub data_root: &'a Path,
    pub timeout: Duration,
    pub permission: Permission<'a>,
}

/// Exit code and messages of a start. The code is missing when the process did not end by itself.
pub(super) struct Ended {
    pub exit_code: Option<i32>,
    pub output: Output,
}

impl Start<'_> {
    /// Run the engine and follow its messages. They stay available for the report when the run fails.
    /// Its standard output would reach the log unread, so it is dropped.
    pub async fn run(
        &self,
        arguments: &[String],
        stages: Stages,
        cancel: &CancellationToken,
        progress: impl Fn(Progress),
    ) -> Result<(Ended, Result<()>)> {
        let printed = tempfile::NamedTempFile::new()?;
        let mut output = Output::new(printed.reopen()?, stages);
        let stderr = printed.reopen()?;
        let call = Call {
            engine: LabsEngine::AcemusicCpp,
            executable: self.executable,
            data_root: self.data_root,
            timeout: self.timeout,
            permission: self.permission,
        };
        let log = call.log();
        let configure = |command: &mut Command| {
            command
                .envs(FULL_PRECISION.map(|name| (name, "1")))
                .stdout(Stdio::null())
                .stderr(stderr);
        };
        let report = |seconds| {
            output.follow(&log);
            progress(output.stages.progress(seconds));
        };
        let outcome = call.run(arguments, cancel, configure, report).await;
        output.follow(&log);
        let exit_code = *outcome.as_ref().unwrap_or(&None);
        Ok((Ended { exit_code, output }, outcome.map(|_| ())))
    }
}

impl Ended {
    /// Name why the engine failed. The exit code does not tell a crash from an error it noticed itself.
    pub fn failure(&self) -> &'static str {
        let failure = self.output.failure.as_ref();
        failure.map_or("inference_failed", |failure| failure.reason)
    }
}
