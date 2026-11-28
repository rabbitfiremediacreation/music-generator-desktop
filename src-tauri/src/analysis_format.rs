use crate::error::{message, Result};
use std::path::Path;

/// Formats ace-server `/understand` can decode: acestep.cpp reads RIFF WAV and
/// passes everything else to minimp3.
pub const ANALYSIS_EXTENSIONS: &[&str] = &["wav", "mp3"];

/// Reject files the engine cannot decode before an analysis starts.
pub(crate) fn ensure_supported(filename: &str) -> Result<()> {
    match extension(filename) {
        Some(extension) if ANALYSIS_EXTENSIONS.contains(&extension.as_str()) => Ok(()),
        _ => Err(message("audio_analysis_type")),
    }
}

/// Name an uploaded file for analysis; recordings without an extension are WAV.
pub(crate) fn upload_filename(filename: String) -> String {
    if extension(&filename).is_some() {
        filename
    } else {
        format!("{filename}.wav")
    }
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
    fn accepts_only_formats_the_engine_decodes() {
        for name in ["idea.wav", "IDEA.MP3", "雨.mp3"] {
            assert!(ensure_supported(name).is_ok(), "{name}");
        }
        for name in ["idea.flac", "memo.m4a", "loop.ogg", "notes.txt", "wav"] {
            assert_eq!(
                ensure_supported(name).unwrap_err().to_string(),
                "audio_analysis_type",
                "{name}"
            );
        }
    }

    #[test]
    fn only_names_without_an_extension_become_wav_recordings() {
        assert_eq!(upload_filename("recording".into()), "recording.wav");
        assert_eq!(upload_filename("idea.mp3".into()), "idea.mp3");
        assert_eq!(upload_filename("memo.m4a".into()), "memo.m4a");
    }
}
