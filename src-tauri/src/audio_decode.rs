//! Turns every recording the app imports into a WAV file, without any engine.
use crate::{
    analysis_format::engine_input,
    audio_export::{self, AudioFormat},
    audio_import::read_selection_with_limit,
    error::{message, Error, Result},
};
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

pub(crate) const MAX_FILE_BYTES: usize = 250 * 1024 * 1024;
pub(crate) const MAX_SECONDS: u64 = 30 * 60;

/// Copy a chosen file into `folder` as WAV or MP3, which the converter of the app reads.
pub(crate) async fn copy(path: &Path, folder: &Path) -> Result<PathBuf> {
    let (path, folder) = (path.to_owned(), folder.to_owned());
    blocking(move || {
        let audio = read_selection_with_limit(&path, MAX_FILE_BYTES)?;
        let (data, name) = engine_input(audio.data, audio.name)?;
        let extension = Path::new(&name).extension().unwrap_or_default();
        let copy = folder.join("source").with_extension(extension);
        std::fs::write(&copy, data)?;
        Ok(copy)
    })
    .await
}

/// The WAV version of a WAV or MP3 file. A new file lies in `folder`, a WAV file stays as it is.
pub(crate) async fn to_wav(
    resources: &Path,
    source: &Path,
    folder: &Path,
    cancel: &CancellationToken,
) -> Result<PathBuf> {
    audio_export::convert(
        resources,
        folder,
        "reference",
        source,
        AudioFormat::Wav,
        cancel,
    )
    .await
    .map_err(|error| match error {
        // The text of this code is about downloads.
        Error::Message(code) if code == "audio_conversion_failed" => message("audio_read"),
        error => error,
    })
}

pub(crate) async fn blocking<T: Send + 'static>(
    task: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(task)
        .await
        .map_err(|error| message(error.to_string()))?
}
