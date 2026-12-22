use super::{answer, call::Call};
use crate::error::{message, Result};
use std::{path::Path, time::Duration};
use tokio_util::sync::CancellationToken;

/// The first start on a graphics card can include compiling its shaders.
const TIMEOUT: Duration = Duration::from_secs(5 * 60);

/// Ask the engine whether it can use the graphics card. This needs no model files.
pub async fn check(executable: &Path, data_root: &Path, cancel: &CancellationToken) -> Result<()> {
    let call = Call {
        executable,
        data_root,
        timeout: TIMEOUT,
    };
    let ended = call.run(&["check".into()], cancel, |_| {}).await?;
    if ended.exit_code == Some(0) {
        return Ok(());
    }
    Err(message(answer::refusal(ended.exit_code, &ended.stdout)))
}
