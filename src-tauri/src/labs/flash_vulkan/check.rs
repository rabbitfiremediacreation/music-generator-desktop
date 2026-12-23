use super::{
    super::{report::Run, LabsEngine},
    answer,
    report::keep_report,
    start::{Ended, Start},
    Permission,
};
use crate::error::{message, Result};
use std::{
    path::Path,
    time::{Duration, Instant},
};
use tokio_util::sync::CancellationToken;

/// The first start on a graphics card can include compiling its shaders.
const TIMEOUT: Duration = Duration::from_secs(5 * 60);

/// Asks the engine whether it can use the graphics card. This needs no model files.
pub struct Check<'a> {
    pub executable: &'a Path,
    pub revision: &'a str,
    pub data_root: &'a Path,
    pub permission: Permission<'a>,
}

impl Check<'_> {
    /// Check the card and keep a test report, so testers can tell why a card is rejected.
    pub async fn run(&self, cancel: &CancellationToken) -> Result<()> {
        let started = Instant::now();
        let start = Start {
            executable: self.executable,
            data_root: self.data_root,
            timeout: TIMEOUT,
            permission: self.permission,
        };
        let (ended, outcome) = match start.run(&["check".into()], cancel, |_| {}).await {
            Ok(ended) => {
                let outcome = verdict(&ended);
                (Some(ended), outcome)
            }
            Err(error) => (None, Err(error)),
        };
        let run = Run {
            engine: LabsEngine::FlashVulkan,
            engine_revision: self.revision,
            song: None,
            elapsed_seconds: started.elapsed().as_secs_f64(),
            exit_code: ended.as_ref().and_then(|ended| ended.exit_code),
            failure: outcome.as_ref().err(),
        };
        keep_report(&run, None, ended.as_ref(), None, self.data_root);
        outcome
    }
}

fn verdict(ended: &Ended) -> Result<()> {
    answer::read_check(ended.exit_code, &ended.stdout)
        .map(|_| ())
        .map_err(message)
}
