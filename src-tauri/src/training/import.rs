//! Copies a recording into a dataset. The original file is only read.
use super::{
    library,
    measure::{measure, Measured},
    origin::Origin,
    recordings, STAGING,
};
use crate::{
    audio_decode::{self, blocking},
    error::{message, Error, Result},
    mastering::audio::Source,
    state::AppState,
    types::id,
    work_folder,
};
use std::path::{Path, PathBuf};

/// The app's own copy of the source file, without its extension.
const SOURCE: &str = "source";
/// The decoded version of files that hold no WAV audio, for playback, exact cuts and trainers.
const DECODED: &str = "decoded.wav";

/// What is known about a recording before the user describes it.
#[derive(Default)]
pub(super) struct Known {
    pub name: String,
    pub caption: String,
    pub lyrics: String,
    pub language: String,
    pub bpm: u32,
    pub key: String,
    pub origin: Option<Origin>,
}

/// Add a file the user chose.
pub(super) async fn file(state: &AppState, dataset: &str, path: &Path) -> Result<()> {
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    let known = Known {
        name: name.into(),
        ..Default::default()
    };
    add(state, dataset, path, known).await
}

/// Add a file that was dropped on the window, which only delivers its content.
pub(crate) async fn upload(
    state: &AppState,
    dataset: &str,
    name: &str,
    data: Vec<u8>,
) -> Result<()> {
    let folder = work_folder::create(&state.db.root)?;
    let name = Path::new(name)
        .file_name()
        .ok_or_else(|| message("audio_type"))?;
    let path = folder.path().join(name);
    tokio::fs::write(&path, data).await?;
    file(state, dataset, &path).await
}

/// Add the original recording of a finished library song with everything known about it.
pub(super) async fn song(state: &AppState, dataset: &str, song: &str) -> Result<()> {
    let song = state.db.song(song)?;
    let path = song
        .audio_path()
        .filter(|_| song.status == "done")
        .ok_or_else(|| message("training_audio_missing"))?;
    add(state, dataset, Path::new(path), library::known(&song)).await
}

/// Copy, decode and measure `input` in a folder of its own, then publish it with its row.
async fn add(state: &AppState, dataset: &str, input: &Path, known: Known) -> Result<()> {
    let root = recordings(&state.db.root);
    std::fs::create_dir_all(&root)?;
    let staging = tempfile::Builder::new().prefix(STAGING).tempdir_in(&root)?;
    let measured = prepare(state, input, staging.path()).await?;
    let id = id();
    let folder = root.join(&id);
    std::fs::rename(staging.path(), &folder)?;
    let added = state
        .db
        .add_training_recording(dataset, &id, &known, &measured);
    if added.is_err() {
        let _ = std::fs::remove_dir_all(folder);
    }
    added
}

/// Fill `folder` with the copy of `input` and, unless that is a readable WAV file, its decoded version.
async fn prepare(state: &AppState, input: &Path, folder: &Path) -> Result<Measured> {
    let cancel = state.runtime.cancellation();
    let work = work_folder::create(&state.db.root)?;
    let readable = audio_decode::copy(input, work.path())
        .await
        .map_err(|error| match error {
            Error::Message(code) if code == "audio_size" => message("training_file_size"),
            Error::Message(code) if code == "audio_analysis_type" => {
                message("training_audio_format")
            }
            Error::Message(code) if code == "audio_analysis_length" => {
                message("training_audio_length")
            }
            error => error,
        })?;
    crate::download::ensure_space(folder, input.metadata()?.len())?;
    let extension = input.extension().unwrap_or_default().to_ascii_lowercase();
    let mut audio = folder.join(SOURCE).with_extension(&extension);
    tokio::fs::copy(input, &audio).await?;
    let wav = audio_decode::to_wav(&state.resources, &readable, work.path(), &cancel).await?;
    if extension != "wav" || Source::open(&audio).is_err() {
        audio = folder.join(DECODED);
        std::fs::rename(wav, &audio)?;
    }
    blocking(move || measure(&audio, &cancel)).await
}

/// The WAV file of a recording.
pub(super) fn audio(root: &Path, id: &str) -> Result<PathBuf> {
    let folder = recordings(root).join(id);
    [
        folder.join(DECODED),
        folder.join(SOURCE).with_extension("wav"),
    ]
    .into_iter()
    .find(|path| path.is_file())
    .ok_or_else(|| message("training_audio_missing"))
}
