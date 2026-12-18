use super::{frames, model, score, Request};
use crate::error::{message, Result};
use serde_json::{json, Value};
use std::{path::Path, process::Stdio};
use tokio::{io::AsyncWriteExt, process::Command};

/// Send one JSON header followed by the raw RGB rasters, in chronological order.
pub(super) async fn run(executable: &Path, models: &Path, request: Request) -> Result<Value> {
    let pictures = tokio::task::spawn_blocking(move || {
        request
            .frames
            .into_iter()
            .map(frames::decode)
            .collect::<Result<Vec<_>>>()
    })
    .await
    .map_err(|_| message("vision_invalid_frame"))??;
    let root = models.join(model::FOLDER);
    let pin = model::manifest();
    let mut prompt = include_str!("score.txt").to_owned();
    if let Some(duration) = request.duration {
        prompt.push_str(&format!("\nScore length: {duration} seconds."));
    }
    let header = json!({
        "model":root.join(pin.model.file),
        "projector":root.join(pin.projector.file),
        "frames":pictures.iter().map(|p| p.dimensions()).collect::<Vec<_>>(),
        "grammar":include_str!("score.gbnf"),
        "prompt":prompt,
    });
    let mut command = Command::new(executable);
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(target_os = "macos")]
    command.env("MUSIC_MODEL_BOOKMARK", crate::sandbox::transfer(models)?);
    #[cfg(windows)]
    command.creation_flags(0x08000000);
    let mut child = command
        .spawn()
        .map_err(|_| message("vision_runtime_missing"))?;
    let mut stdin = child.stdin.take().ok_or_else(|| message("vision_failed"))?;
    stdin.write_all(&serde_json::to_vec(&header)?).await?;
    stdin.write_all(b"\n").await?;
    for picture in pictures {
        stdin.write_all(picture.as_raw()).await?;
    }
    drop(stdin);
    let output = child.wait_with_output().await?;
    if !output.status.success() {
        return Err(message("vision_failed"));
    }
    score::suggestions(&output.stdout)
}
