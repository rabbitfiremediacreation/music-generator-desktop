use super::super::{
    call::{read_within, Call, Permission},
    LabsEngine,
};
use crate::error::Result;
use std::{path::Path, time::Duration};
use tokio_util::sync::CancellationToken;

/// Lets the engine use faster Vulkan features that distort lyrics. The app never passes it on.
const FAST_MODE: &str = "ONE_FLASH_FAST_VULKAN";

/// A complete answer has about two kilobytes.
const MAX_ANSWER_BYTES: u64 = 64 * 1024;

/// One start of the engine, which answers on its standard output.
pub(super) struct Start<'a> {
    pub executable: &'a Path,
    pub data_root: &'a Path,
    pub timeout: Duration,
    pub permission: Permission<'a>,
}

/// Exit code and standard output of a process that ended by itself.
pub(super) struct Ended {
    pub exit_code: Option<i32>,
    pub stdout: Vec<u8>,
}

impl Start<'_> {
    pub async fn run(
        &self,
        arguments: &[String],
        cancel: &CancellationToken,
        elapsed: impl FnMut(u64),
    ) -> Result<Ended> {
        let answer = tempfile::NamedTempFile::new()?;
        let stdout = answer.reopen()?;
        let call = Call {
            engine: LabsEngine::FlashVulkan,
            executable: self.executable,
            data_root: self.data_root,
            timeout: self.timeout,
            permission: self.permission,
        };
        let configure = |command: &mut std::process::Command| {
            command.env_remove(FAST_MODE).stdout(stdout);
        };
        let exit_code = call.run(arguments, cancel, configure, elapsed).await?;
        let stdout = read_within(answer.path(), MAX_ANSWER_BYTES).await?;
        Ok(Ended {
            exit_code,
            stdout: stdout.unwrap_or_default(),
        })
    }
}
