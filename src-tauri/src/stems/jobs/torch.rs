use crate::{
    error::{message, Result},
    state::AppState,
    stems::engine,
};
use std::{
    path::Path,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
    time::Duration,
};
use tokio_util::sync::CancellationToken;

pub(super) async fn separate(
    state: &AppState,
    config: &Path,
    cancel: &CancellationToken,
    timeout: Duration,
    phase: &impl Fn(&str),
) -> Result<&'static str> {
    let backend = Mutex::new("unknown");
    let unavailable = AtomicBool::new(false);
    let result = engine::execute(
        state,
        "separate",
        &[config.as_os_str().into()],
        cancel,
        timeout,
        |value| {
            if let Some(device) = value["device"].as_str() {
                *backend.lock().unwrap() = match device {
                    "cpu" => "cpu",
                    "mps" => "metal",
                    "cuda" => "cuda",
                    _ => "unknown",
                };
            }
            if value["error"] == "stem_backend_unavailable" {
                unavailable.store(true, Ordering::Relaxed);
            }
            if let Some(stage @ ("loading" | "preparing" | "separating" | "validating")) =
                value["phase"].as_str()
            {
                phase(stage);
            }
        },
        "stem_engine_failed",
    )
    .await;
    if unavailable.into_inner() {
        result.map_err(|_| message("stem_backend_unavailable"))?;
    } else {
        result?;
    }
    Ok(backend.into_inner().unwrap())
}
