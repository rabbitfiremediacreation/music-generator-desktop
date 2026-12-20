use crate::error::{message, Error};

/// Why a finished render cannot become the longer song.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Rejection {
    Format,
    Length,
    Silent,
}

impl Rejection {
    /// Log the reason alone, without song details, and return the message for the user.
    pub(super) fn report(self) -> Error {
        tracing::warn!(reason = ?self, "Song extension rejected");
        message(match self {
            Self::Format | Self::Length => "extend_result_invalid",
            Self::Silent => "extend_result_silent",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{super::Extension, Rejection};
    use crate::stems::wave::{header, WaveFormat};
    use std::io::Cursor;

    fn wav(seconds: usize, rate: u32, channels: u16, sample: u8) -> Vec<u8> {
        let frames = seconds * rate as usize;
        let mut wav = Vec::new();
        header(&mut wav, WaveFormat::Pcm16, frames as u64, rate, channels).unwrap();
        wav.resize(wav.len() + frames * usize::from(channels) * 2, sample);
        wav
    }

    #[test]
    fn names_the_reason_for_each_unusable_render() {
        let extension = Extension::read(&mut Cursor::new(wav(1, 48_000, 2, 1)), None).unwrap();
        for (render, expected) in [
            (b"not a WAV".to_vec(), Err(Rejection::Format)),
            (wav(31, 44_100, 2, 1), Err(Rejection::Format)),
            (wav(31, 48_000, 1, 1), Err(Rejection::Format)),
            (wav(30, 48_000, 2, 1), Err(Rejection::Length)),
            (wav(31, 48_000, 2, 0), Err(Rejection::Silent)),
            (wav(31, 48_000, 2, 1), Ok(44)),
        ] {
            assert_eq!(extension.inspect(&render), expected);
        }
    }
}
