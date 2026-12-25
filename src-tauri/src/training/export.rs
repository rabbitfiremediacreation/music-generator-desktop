//! Hands the clips of a dataset to a trainer.
use super::{
    dataset::{Clip, Recording, Split},
    import,
    origin::ensure_allowed,
};
use crate::{
    db::Database,
    error::{message, Error, Result},
    mastering::audio::{Block, Sink, Source},
    signal::resample::resample,
    stems::wave::WaveFormat,
};
use serde::Serialize;
use std::path::{Path, PathBuf};
use tokio_util::sync::CancellationToken;

/// One entry of `items` or `held_out` in the request of the trainers. Unknown facts are left out.
#[derive(Debug, Serialize, PartialEq)]
pub struct Item {
    pub audio: PathBuf,
    pub caption: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub lyrics: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub language: String,
    #[serde(skip_serializing_if = "is_unknown")]
    pub bpm: u32,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub key: String,
}

fn is_unknown(bpm: &u32) -> bool {
    *bpm == 0
}

/// Which clips a trainer needs, and in which form.
#[derive(Clone, Copy)]
pub struct Request<'a> {
    pub dataset: &'a str,
    /// The provider of the model that is trained, as in the model catalog.
    pub target: &'a str,
    pub split: Split,
    /// The sample rate of the model in hertz.
    pub rate: u32,
}

/// Write the requested clips into `folder` as stereo WAV and describe them for the trainer.
///
/// An unchanged clip gives the same bytes every time, so the trainers find it in their cache.
/// Fails with `training_not_ready` if the dataset still has issues, and with `training_origin`
/// if a license forbids to train the target with it. This blocks for as long as the audio
/// takes, so call it from a blocking task.
pub fn write_items(
    db: &Database,
    request: Request<'_>,
    folder: &Path,
    cancel: &CancellationToken,
) -> Result<Vec<Item>> {
    let dataset = db.training_dataset(request.dataset)?;
    if !dataset.ready {
        return Err(message("training_not_ready"));
    }
    ensure_allowed(&dataset, request.target)?;
    let mut items = Vec::new();
    for recording in dataset.recordings {
        if recording.split != request.split {
            continue;
        }
        let mut source = Source::open(&import::audio(&db.root, &recording.id)?)?;
        for clip in &recording.clips {
            if cancel.is_cancelled() {
                return Err(Error::Cancelled);
            }
            let audio = folder.join(format!("{}.wav", clip.id));
            write(&mut source, clip, request.rate, &audio)?;
            items.push(item(&recording, clip, audio));
        }
    }
    Ok(items)
}

fn item(recording: &Recording, clip: &Clip, audio: PathBuf) -> Item {
    Item {
        audio,
        caption: clip.caption.clone(),
        lyrics: clip.lyrics.clone(),
        language: recording.language.clone(),
        bpm: recording.bpm,
        key: recording.key.clone(),
    }
}

/// Cut one clip out of its recording and convert it.
fn write(source: &mut Source, clip: &Clip, rate: u32, target: &Path) -> Result<()> {
    let frame = |second: f64| (second * f64::from(source.rate)).round() as u64;
    source.select(frame(clip.start)..frame(clip.end))?;
    let (mut samples, mut block) = (Vec::new(), Block::new());
    loop {
        source.read(&mut block)?;
        if block.is_empty() {
            break;
        }
        samples.extend(block.iter().map(|pair| pair.map(|sample| sample as f32)));
    }
    let converted = resample(samples, source.rate, rate);
    let mut sink = Sink::create(target, WaveFormat::Float32, converted.len() as u64, rate, 2)?;
    for part in converted.chunks(crate::mastering::audio::BLOCK) {
        block.clear();
        block.extend(part.iter().map(|pair| pair.map(f64::from)));
        sink.write(&block)?;
    }
    sink.finish()
}
