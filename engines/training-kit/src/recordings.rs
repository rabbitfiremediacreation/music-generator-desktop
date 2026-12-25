//! The recordings of a request and their prepared forms, kept so that none is prepared twice.

use crate::{
    events::{Code, Event, Failure, Phase},
    files,
    request::Item,
    wav::{self, Stereo, RATE},
};
use anyhow::{ensure, Context, Result};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

const SHORTEST_SECONDS: usize = 1;
const LONGEST_SECONDS: usize = 600;

/// A name for the prepared form of every recording. It covers all that shapes it, which
/// `identity` puts together from the item and the checksum of its audio.
pub fn identify(items: &[&Item], identity: impl Fn(&Item, &str) -> Value) -> Result<Vec<String>> {
    let progress = |completed| Event::progress(Phase::Prepare, completed, items.len(), None);
    progress(0);
    let names = items.iter().enumerate().map(|(index, item)| {
        let audio = files::checksum(&item.audio)
            .context(Failure::in_recording(Code::AudioUnreadable, index))?;
        progress(index + 1);
        let identity = identity(item, &audio).to_string();
        Ok(format!("{:x}", Sha256::digest(identity)))
    });
    names.collect()
}

/// Read the audio of recording `index`.
pub fn read(item: &Item, index: usize) -> Result<Stereo> {
    let unreadable = Failure::in_recording(Code::AudioUnreadable, index);
    let recording = wav::read(&item.audio).context(unreadable)?;
    ensure!(recording.frames() >= SHORTEST_SECONDS * RATE, unreadable);
    ensure!(
        recording.frames() <= LONGEST_SECONDS * RATE,
        Failure::in_recording(Code::AudioTooLong, index)
    );
    Ok(recording)
}

/// Let `write` make the files of `places` that are missing. The tools it needs are only opened if
/// there are any.
pub fn fill<Tools>(
    places: &[PathBuf],
    open: impl FnOnce() -> Result<Tools>,
    write: impl Fn(&Tools, usize, &Path) -> Result<()>,
) -> Result<()> {
    let missing = (0..places.len()).filter(|index| !places[*index].is_file());
    let missing: Vec<usize> = missing.collect();
    let kept = places.len() - missing.len();
    let progress = |completed| Event::progress(Phase::Cache, completed, places.len(), None);
    progress(kept);
    if missing.is_empty() {
        return Ok(());
    }
    let tools = open()?;
    for (made, index) in missing.into_iter().enumerate() {
        files::replace(&places[index], |file| write(&tools, index, file))?;
        progress(kept + made + 1);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::fs;

    fn item(audio: PathBuf) -> Item {
        serde_json::from_value(json!({"audio": audio, "caption": "a calm melody"})).unwrap()
    }

    #[test]
    fn only_missing_recordings_are_prepared() {
        let folder = std::env::temp_dir().join(format!("kit-recordings-{}", std::process::id()));
        let places = ["a", "b", "c"].map(|name| folder.join(name));
        fs::create_dir_all(&folder).unwrap();
        fs::write(&places[1], "kept").unwrap();
        let write =
            |tools: &&str, index, file: &Path| Ok(fs::write(file, format!("{tools} {index}"))?);
        fill(&places, || Ok("made"), write).unwrap();
        let contents = places
            .each_ref()
            .map(|place| fs::read_to_string(place).unwrap());
        assert_eq!(contents, ["made 0", "kept", "made 2"]);
        fill(&places, || panic!("nothing is missing"), write).unwrap();
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_missing_recording_is_named() {
        let missing = item("/missing.wav".into());
        let error = identify(&[&missing], |_, audio| json!(audio)).unwrap_err();
        let failure = error.downcast_ref::<Failure>().unwrap();
        assert_eq!(
            (failure.code, failure.item),
            (Code::AudioUnreadable, Some(0))
        );
    }
}
