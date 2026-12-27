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
    codecs::{
        audio::well_known::{CODEC_ID_MP3, CODEC_ID_OPUS},
        registry::CodecRegistry,
        CodecParameters,
    },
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

pub(crate) enum PacketPolicy {
    Strict,
    PreserveMp3Timing,
}

/// Stream playable frames and the track's estimated length. Unlike the built-in decoders,
/// symphonia-opus leaves encoder delay and final packet padding in its output.
/// Only check MP3 length with gapless metadata. Bitrate estimates can overstate it.
pub(crate) fn packets(
    input: Box<dyn MediaSource>,
    codecs: &CodecRegistry,
    policy: PacketPolicy,
    failure: fn(DecodeError) -> Error,
    mut append: impl FnMut(&GenericAudioBufferRef<'_>, Range<usize>, Option<u64>) -> Result<()>,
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
    let recover_mp3 =
        parameters.codec == CODEC_ID_MP3 && matches!(policy, PacketPolicy::PreserveMp3Timing);
    let length = track.num_frames;
    let declared_frames = length.filter(|_| track.delay.is_some());
    let mut frames = 0;
    let mut decoded = false;
    let mut delay = if opus {
        track.delay.unwrap_or(0) as usize
    } else {
        0
    };
    let mut decoder = codecs
        .make_audio_decoder(parameters, &Default::default())
        .map_err(failure)?;
    while let Some(mut packet) = format.next_packet().map_err(failure)? {
        if packet.track_id != track_id {
            continue;
        }
        let audio = match decoder.decode(&packet) {
            Ok(audio) => {
                decoded |= audio.frames() > 0;
                audio
            }
            Err(DecodeError::DecodeError(_)) if recover_mp3 && mute_mp3_frame(&mut packet.data) => {
                decoder.decode(&packet).map_err(failure)?
            }
            Err(error) => return Err(failure(error)),
        };
        let first = delay.min(audio.frames());
        delay -= first;
        let padding = if opus {
            packet.trim_end.get() as usize
        } else {
            0
        };
        let end = audio.frames().saturating_sub(padding);
        if first < end {
            append(&audio, first..end, length)?;
            frames += (end - first) as u64;
        }
    }
    if recover_mp3 && (!decoded || declared_frames.is_some_and(|total| frames < total)) {
        return Err(failure(DecodeError::DecodeError("incomplete MP3 stream")));
    }
    Ok(())
}

/// A Layer III frame can store audio data for later frames in its bit reservoir.
/// Clear only the side information so the decoder consumes the frame as silence
/// while retaining those bytes, the synthesis history and the gapless trims.
fn mute_mp3_frame(frame: &mut [u8]) -> bool {
    let [0xff, flags, _, mode, ..] = *frame else {
        return false;
    };
    let mpeg1 = flags & 0x18 == 0x18;
    let mono = mode >> 6 == 3;
    let start = if flags & 1 == 0 { 6 } else { 4 };
    let bytes = match (mpeg1, mono) {
        (true, false) => 32,
        (false, true) => 9,
        _ => 17,
    };
    let Some(side_info) = frame.get_mut(start..start + bytes) else {
        return false;
    };
    side_info.fill(0);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn muting_keeps_the_mp3_header_crc_and_bit_reservoir() {
        for (flags, mode, side_info) in [
            (0xfb, 0x00, 4..36),
            (0xfa, 0xc0, 6..23),
            (0xf3, 0x40, 4..21),
            (0xe2, 0xc0, 6..15),
        ] {
            let mut frame = [0xff; 64];
            frame[1] = flags;
            frame[3] = mode;
            let mut expected = frame;
            expected[side_info].fill(0);
            assert!(mute_mp3_frame(&mut frame));
            assert_eq!(frame, expected);
        }
        assert!(!mute_mp3_frame(&mut [0xff; 8]));
    }
}
