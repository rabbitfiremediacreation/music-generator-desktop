use crate::error::{message, Result};
use std::path::Path;

mod transcode;

/// Formats ace-server `/understand` can decode: acestep.cpp reads RIFF WAV and
/// passes everything else to minimp3.
const ENGINE_EXTENSIONS: &[&str] = &["wav", "mp3"];

/// The formats of the audio analysis. AIFF is missing in `AUDIO_EXTENSIONS` because that list
/// also opens the stem separation, which hands the original file to its own decoder.
pub(crate) const ANALYSIS_EXTENSIONS: &[&str] =
    &["wav", "mp3", "flac", "m4a", "ogg", "aif", "aiff"];

/// Reject other file types by name before an analysis starts.
pub(crate) fn ensure_supported(filename: &str) -> Result<()> {
    if has_extension(filename, ANALYSIS_EXTENSIONS) {
        Ok(())
    } else {
        Err(message("audio_analysis_type"))
    }
}

/// Prepare the upload for ace-server: WAV and MP3 stay untouched, other supported recordings
/// become WAV. The content decides, so a codec without a decoder fails under any file name.
pub(crate) fn engine_input(data: Vec<u8>, filename: String) -> Result<(Vec<u8>, String)> {
    if has_extension(&filename, ENGINE_EXTENSIONS) && !transcode::is_container(&data) {
        return Ok((data, filename));
    }
    let wav = transcode::to_wav(data)?;
    Ok((
        wav,
        Path::new(&filename)
            .with_extension("wav")
            .to_string_lossy()
            .into_owned(),
    ))
}

/// Name an uploaded file for analysis; recordings without an extension are WAV.
pub(crate) fn upload_filename(filename: String) -> String {
    if extension(&filename).is_some() {
        filename
    } else {
        format!("{filename}.wav")
    }
}

fn has_extension(filename: &str, allowed: &[&str]) -> bool {
    extension(filename).is_some_and(|extension| allowed.contains(&extension.as_str()))
}

/// Lower-case file extension, if the name has one.
fn extension(filename: &str) -> Option<String> {
    Path::new(filename)
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_the_analysis_formats_by_name() {
        for name in [
            "idea.wav", "IDEA.MP3", "雨.flac", "memo.m4a", "loop.ogg", "mix.aif", "Mix.AIFF",
        ] {
            assert!(ensure_supported(name).is_ok(), "{name}");
        }
        for name in ["voice.opus", "notes.txt", "wav", "aiff"] {
            assert_eq!(
                ensure_supported(name).unwrap_err().to_string(),
                "audio_analysis_type",
                "{name}"
            );
        }
    }

    #[test]
    fn wav_and_mp3_reach_the_engine_unchanged() {
        let mp3 = include_bytes!("../tests/fixtures/silent.mp3").to_vec();
        for (data, name) in [(b"RIFF1234WAVE".to_vec(), "雨.WAV"), (mp3, "idea.mp3")] {
            let (sent, filename) = engine_input(data.clone(), name.into()).unwrap();
            assert_eq!(sent, data);
            assert_eq!(filename, name);
        }
    }

    #[test]
    fn converted_recordings_are_sent_as_wav_whatever_their_name() {
        let memo = include_bytes!("../tests/fixtures/analysis/tone-aac.m4a");
        for name in ["Neue Aufnahme 1.m4a", "Neue Aufnahme 1.mp3"] {
            let (sent, filename) = engine_input(memo.to_vec(), name.into()).unwrap();
            assert!(sent.starts_with(b"RIFF"), "{name}");
            assert_eq!(filename, "Neue Aufnahme 1.wav");
        }
    }

    #[test]
    fn opus_is_refused_by_its_codec_under_any_supported_name() {
        let opus = include_bytes!("../tests/fixtures/analysis/tone-opus.ogg");
        for name in ["voice.ogg", "voice.mp3", "voice.wav", "voice.m4a"] {
            let error = engine_input(opus.to_vec(), name.into()).unwrap_err();
            assert_eq!(error.to_string(), "audio_analysis_type", "{name}");
        }
    }

    #[test]
    fn only_names_without_an_extension_become_wav_recordings() {
        assert_eq!(upload_filename("recording".into()), "recording.wav");
        assert_eq!(upload_filename("idea.mp3".into()), "idea.mp3");
        assert_eq!(upload_filename("memo.m4a".into()), "memo.m4a");
    }
}
