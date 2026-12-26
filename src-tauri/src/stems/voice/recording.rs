//! A short recording of a voice, spoken or sung. It replaces a trained voice.
use crate::{
    audio_decode,
    audio_facts::float_data,
    audio_import::AUDIO_EXTENSIONS,
    error::{message, Error, Result},
    mastering::audio::{Block, Sink, Source},
    signal::resample::resample,
    state::AppState,
    stems::{model::RATE, wave::WaveFormat},
};
use std::path::{Path, PathBuf};

const MIN_SECONDS: usize = 8;
/// More does not improve the result but takes longer.
const USED_SECONDS: usize = 15;
/// About -50 dBFS. Everything below counts as silence before and after the voice.
const AUDIBLE: f32 = 0.003;

fn is_audio(path: &Path) -> bool {
    path.extension().is_some_and(|extension| {
        AUDIO_EXTENSIONS
            .iter()
            .any(|known| extension.eq_ignore_ascii_case(known))
    })
}

/// Replace a picked recording by its WAV version in `folder`. Other files stay as they are.
pub(super) async fn decode(
    state: &AppState,
    picked: Vec<PathBuf>,
    folder: &Path,
) -> Result<Vec<PathBuf>> {
    let [recording] = picked.as_slice() else {
        return Ok(picked);
    };
    if !is_audio(recording) {
        return Ok(picked);
    }
    let cancel = state.runtime.cancellation();
    let wav = async {
        let copy = audio_decode::copy(recording, folder).await?;
        audio_decode::to_wav(&state.resources, &copy, folder, &cancel).await
    }
    .await
    .map_err(|error| match error {
        Error::Cancelled => error,
        _ => message("stem_voice_recording"),
    })?;
    let mut name = recording.file_stem().unwrap_or_default().to_os_string();
    name.push(".wav");
    let named = folder.join("named");
    std::fs::create_dir_all(&named)?;
    let named = named.join(name);
    std::fs::rename(wav, &named)?;
    Ok(vec![named])
}

/// Write the part of a WAV file that the engine listens to: the first seconds with a voice.
pub(super) fn cut(wav: &Path, to: &Path) -> Result<()> {
    let unreadable = |_| message("stem_voice_recording");
    let mut source = Source::open(wav).map_err(unreadable)?;
    let rate = source.rate as usize;
    let mut voice = Vec::new();
    let mut block = Block::new();
    while voice.len() < USED_SECONDS * rate {
        source.read(&mut block).map_err(unreadable)?;
        if block.is_empty() {
            break;
        }
        let frames = block.iter().map(|pair| pair.map(|sample| sample as f32));
        let waiting = voice.is_empty();
        voice.extend(frames.skip_while(|frame| waiting && !audible(frame)));
    }
    voice.truncate(USED_SECONDS * rate);
    voice.truncate(voice.iter().rposition(audible).map_or(0, |last| last + 1));
    if voice.len() < MIN_SECONDS * rate {
        return Err(message("stem_voice_short"));
    }
    let voice: Block = resample(voice, source.rate, RATE)
        .into_iter()
        .map(|pair| pair.map(f64::from))
        .collect();
    let mut sink = Sink::create(to, WaveFormat::Float32, voice.len() as u64, RATE, 2)?;
    sink.write(&voice)?;
    sink.finish()
}

fn audible(frame: &[f32; 2]) -> bool {
    frame.iter().any(|sample| sample.abs() > AUDIBLE)
}

/// A stored recording must still be the kind of file that `cut` writes.
pub(super) fn check(path: &Path) -> Result<()> {
    float_data(&mut std::fs::File::open(path)?)
        .map(drop)
        .map_err(|_| message("stem_voice_recording"))
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// A tone between two stretches of silence, each given in seconds.
    pub(in crate::stems::voice) fn write(path: &Path, rate: u32, parts: [usize; 3]) {
        let level = [0.0, 0.2, 0.0];
        let samples: Block = parts
            .iter()
            .zip(level)
            .flat_map(|(seconds, level)| vec![[level; 2]; seconds * rate as usize])
            .collect();
        let frames = samples.len() as u64;
        let mut sink = Sink::create(path, WaveFormat::Pcm16, frames, rate, 2).unwrap();
        sink.write(&samples).unwrap();
        sink.finish().unwrap();
    }

    fn seconds(parts: [usize; 3], rate: u32) -> Result<f64> {
        let folder = tempfile::tempdir().unwrap();
        let (wav, voice) = (folder.path().join("in.wav"), folder.path().join("out.wav"));
        write(&wav, rate, parts);
        cut(&wav, &voice)?;
        check(&voice)?;
        let stored = Source::open(&voice)?;
        assert_eq!((stored.rate, stored.channels), (RATE, 2));
        Ok(stored.frames as f64 / f64::from(RATE))
    }

    #[test]
    fn keeps_the_first_seconds_of_sound_at_the_track_rate() {
        assert!((seconds([3, 9, 4], 48_000).unwrap() - 9.0).abs() < 0.01);
        assert!((seconds([0, 40, 0], 44_100).unwrap() - 15.0).abs() < 0.01);
        assert!((seconds([1, 8, 0], 96_000).unwrap() - 8.0).abs() < 0.01);
    }

    #[test]
    fn refuses_recordings_without_enough_sound() {
        for parts in [[0, 7, 0], [20, 0, 0], [5, 3, 20]] {
            let error = seconds(parts, 44_100).unwrap_err();
            assert_eq!(error.to_string(), "stem_voice_short");
        }
    }

    #[test]
    fn refuses_a_file_that_holds_no_audio() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("in.wav");
        std::fs::write(&file, b"no audio").unwrap();
        for result in [cut(&file, &folder.path().join("out.wav")), check(&file)] {
            assert_eq!(result.unwrap_err().to_string(), "stem_voice_recording");
        }
    }
}
