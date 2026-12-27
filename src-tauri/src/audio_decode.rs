//! Turns every recording the app imports into a WAV file, without any engine.
use crate::{
    analysis_format::engine_input,
    audio_export::{self, AudioFormat},
    audio_import::read_selection_with_limit,
    error::{message, Error, Result},
};
use std::{
    ops::Range,
    path::{Path, PathBuf},
};
use symphonia::core::{
    audio::GenericAudioBufferRef,
    codecs::{audio::well_known::CODEC_ID_OPUS, registry::CodecRegistry, CodecParameters},
    errors::Error as DecodeError,
    formats::{probe::Hint, TrackType},
    io::{MediaSource, MediaSourceStream},
};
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

/// Stream playable frames from the default audio track. Unlike the built-in decoders,
/// symphonia-opus leaves encoder delay and final packet padding in its output.
pub(crate) fn packets(
    input: Box<dyn MediaSource>,
    codecs: &CodecRegistry,
    failure: fn(DecodeError) -> Error,
    mut append: impl FnMut(&GenericAudioBufferRef<'_>, Range<usize>) -> Result<()>,
) -> Result<()> {
    let stream = MediaSourceStream::new(input, Default::default());
    let mut format = symphonia::default::get_probe()
        .probe(&Hint::new(), stream, Default::default(), Default::default())
        .map_err(failure)?;
    let track = format
        .default_track(TrackType::Audio)
        .ok_or_else(|| failure(DecodeError::Unsupported("missing audio track")))?;
    let track_id = track.id;
    let parameters = track
        .codec_params
        .as_ref()
        .and_then(CodecParameters::audio)
        .ok_or_else(|| failure(DecodeError::Unsupported("missing audio parameters")))?;
    let opus = parameters.codec == CODEC_ID_OPUS;
    let mut delay = if opus {
        track.delay.unwrap_or(0) as usize
    } else {
        0
    };
    let mut decoder = codecs
        .make_audio_decoder(parameters, &Default::default())
        .map_err(failure)?;
    while let Some(packet) = format.next_packet().map_err(failure)? {
        if packet.track_id == track_id {
            let audio = decoder.decode(&packet).map_err(failure)?;
            let first = delay.min(audio.frames());
            delay -= first;
            let padding = if opus {
                packet.trim_end.get() as usize
            } else {
                0
            };
            let end = audio.frames().saturating_sub(padding);
            if first < end {
                append(&audio, first..end)?;
            }
        }
    }
    Ok(())
}
