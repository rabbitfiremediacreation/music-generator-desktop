use crate::{
    error::{message, Error, Result},
    stems::wave::{header, WaveFormat},
};
use std::io::Cursor;
use symphonia::core::{
    audio::GenericAudioBufferRef,
    codecs::CodecParameters,
    errors::Error as DecodeError,
    formats::{probe::Hint, TrackType},
    io::MediaSourceStream,
};

/// Decoded PCM a single analysis may occupy: eleven minutes of 48 kHz stereo,
/// and well below the 256 MiB request limit of ace-server.
const MAX_PCM_BYTES: usize = 128 * 1024 * 1024;
const HEADER_BYTES: usize = 44;
const SAMPLE_BYTES: usize = 2;
/// ace-server reads the first two channels of a WAV and ignores the rest.
const MAX_CHANNELS: usize = 2;
/// Symphonia reports an M4A cut off before its trailing index as unsupported.
const MISSING_MP4_INDEX: &str = "isomp4: missing moov atom";

/// Whether the content is a FLAC, MP4, Ogg or AIFF container, whatever the file is called.
pub(super) fn is_container(data: &[u8]) -> bool {
    data.starts_with(b"fLaC")
        || data.starts_with(b"OggS")
        || data.get(4..8) == Some(b"ftyp")
        || is_aiff(data)
}

fn is_aiff(data: &[u8]) -> bool {
    data.starts_with(b"FORM") && matches!(data.get(8..12), Some(b"AIFF" | b"AIFC"))
}

/// Decode FLAC, M4A (AAC-LC/ALAC), Ogg Vorbis or AIFF (PCM) to 16-bit WAV in memory.
/// The sample rate stays as recorded because ace-server resamples to 48 kHz itself.
pub(super) fn to_wav(data: Vec<u8>) -> Result<Vec<u8>> {
    to_wav_within(data, MAX_PCM_BYTES)
}

fn to_wav_within(data: Vec<u8>, max_pcm_bytes: usize) -> Result<Vec<u8>> {
    let stream = MediaSourceStream::new(Box::new(Cursor::new(data)), Default::default());
    let mut format = symphonia::default::get_probe()
        .probe(&Hint::new(), stream, Default::default(), Default::default())
        .map_err(failure)?;
    let track = format
        .default_track(TrackType::Audio)
        .ok_or_else(unsupported)?;
    let track_id = track.id;
    let parameters = track
        .codec_params
        .as_ref()
        .and_then(CodecParameters::audio)
        .ok_or_else(unsupported)?;
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(parameters, &Default::default())
        .map_err(failure)?;
    let mut wav = Wav::new(max_pcm_bytes);
    while let Some(packet) = format.next_packet().map_err(failure)? {
        if packet.track_id == track_id {
            wav.append(&decoder.decode(&packet).map_err(failure)?)?;
        }
    }
    wav.finish()
}

/// Tell a missing decoder apart from damaged data.
fn failure(error: DecodeError) -> Error {
    tracing::debug!(%error, "Could not decode audio for analysis");
    match error {
        DecodeError::Unsupported(MISSING_MP4_INDEX) => message("audio_read"),
        DecodeError::Unsupported(_) => unsupported(),
        _ => message("audio_read"),
    }
}

fn unsupported() -> Error {
    message("audio_analysis_type")
}

/// 16-bit PCM WAV that grows in memory up to a fixed limit.
struct Wav {
    bytes: Vec<u8>,
    max_bytes: usize,
    rate: u32,
    channels: usize,
    samples: Vec<i16>,
}

impl Wav {
    fn new(max_pcm_bytes: usize) -> Self {
        Self {
            bytes: vec![0; HEADER_BYTES],
            max_bytes: HEADER_BYTES + max_pcm_bytes,
            rate: 0,
            channels: 0,
            samples: Vec::new(),
        }
    }

    /// Add one decoded packet, refusing it before the limit is exceeded.
    fn append(&mut self, audio: &GenericAudioBufferRef<'_>) -> Result<()> {
        let source_channels = audio.num_planes();
        if audio.frames() == 0 || source_channels == 0 {
            return Ok(());
        }
        self.rate = audio.spec().rate();
        self.channels = source_channels.min(MAX_CHANNELS);
        if self.bytes.len() + audio.frames() * self.channels * SAMPLE_BYTES > self.max_bytes {
            return Err(message("audio_analysis_length"));
        }
        audio.copy_to_vec_interleaved(&mut self.samples);
        let kept = self
            .samples
            .chunks_exact(source_channels)
            .flat_map(|frame| &frame[..self.channels]);
        self.bytes
            .extend(kept.flat_map(|sample| sample.to_le_bytes()));
        Ok(())
    }

    /// Write the header now that the size is known; a file without audio counts as unreadable.
    fn finish(mut self) -> Result<Vec<u8>> {
        let pcm_bytes = self.bytes.len() - HEADER_BYTES;
        if pcm_bytes == 0 {
            return Err(message("audio_read"));
        }
        let frames = pcm_bytes / (self.channels * SAMPLE_BYTES);
        header(
            &mut &mut self.bytes[..HEADER_BYTES],
            WaveFormat::Pcm16,
            frames as u64,
            self.rate,
            self.channels as u16,
        )?;
        Ok(self.bytes)
    }
}

#[cfg(test)]
mod tests;
