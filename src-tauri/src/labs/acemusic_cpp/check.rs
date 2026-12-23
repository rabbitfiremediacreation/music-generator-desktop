use super::{
    super::{report::Run, LabsEngine},
    report::Details,
    stages::Stages,
    start::{Ended, Start, DEVICE},
    Permission,
};
use crate::error::Result;
use std::{
    path::Path,
    time::{Duration, Instant},
};
use tokio_util::sync::CancellationToken;

/// A graphics driver can take its time when it starts.
const TIMEOUT: Duration = Duration::from_secs(5 * 60);
/// No device has this name, so the engine lists the ones it has and ends. It opens no model before that.
const LIST_DEVICES: [&str; 8] = [
    "--device",
    "none",
    "--lm",
    "none",
    "--dit",
    "none",
    "--decoder",
    "none",
];

/// Exit code of the engine after it refused a device name.
const UNKNOWN_DEVICE: i32 = 1;

/// Asks the engine whether it can use a graphics card. This needs no model files.
pub struct Check<'a> {
    pub executable: &'a Path,
    pub revision: &'a str,
    pub data_root: &'a Path,
    pub permission: Permission<'a>,
}

impl Check<'_> {
    /// Look for a card and keep a test report, so testers can tell what the engine found.
    pub async fn run(&self, cancel: &CancellationToken) -> Result<()> {
        let started = Instant::now();
        let start = Start {
            executable: self.executable,
            data_root: self.data_root,
            timeout: TIMEOUT,
            permission: self.permission,
        };
        let arguments = LIST_DEVICES.map(String::from);
        let (ended, outcome) = start
            .run(&arguments, Stages::default(), cancel, |_| {})
            .await?;
        let outcome = outcome.and_then(|()| verdict(&ended));
        Run {
            engine: LabsEngine::AcemusicCpp,
            engine_revision: self.revision,
            song: None,
            elapsed_seconds: started.elapsed().as_secs_f64(),
            exit_code: ended.exit_code,
            failure: outcome.as_ref().err(),
        }
        .keep_report(Details::of_check(&ended), self.data_root);
        outcome
    }
}

/// An engine that cannot even list its devices found no working Vulkan driver. One that lists a card and
/// then ends in another way than expected cannot be trusted with it.
fn verdict(ended: &Ended) -> Result<()> {
    let mut devices = ended.output.devices.iter().flatten();
    if !devices.any(|device| device == DEVICE) {
        return Err(LabsEngine::AcemusicCpp.error("device_unavailable"));
    }
    if ended.output.crashed || ended.exit_code != Some(UNKNOWN_DEVICE) {
        return Err(LabsEngine::AcemusicCpp.error("inference_failed"));
    }
    Ok(())
}
